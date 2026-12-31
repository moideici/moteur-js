//! `Temporal` : le polyfill de référence (temporal.js), évalué seulement quand une page y touche, et les
//! fuseaux horaires qu'il demande, lus dans la base du système (fichiers TZif).

use crate::natif::a;
use crate::tas::{ent, INDEF};
use crate::vm::{Res, Vm};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

const BASE: &str = "/usr/share/zoneinfo";

/// Règle d'une bascule : mois, semaine (5 : la dernière), jour de la semaine, heure locale en secondes.
#[derive(Clone, Copy)]
struct Bascule {
    mois: i64,
    semaine: i64,
    jour: i64,
    heure: i64,
}

#[derive(Default)]
struct Fuseau {
    /// Instants des changements et décalage à partir de chacun.
    changements: Vec<(i64, i64)>,
    avant: i64,
    /// Au-delà du dernier changement écrit : décalage d'hiver, puis celui d'été et ses deux bascules.
    suite: Option<(i64, Option<(i64, Bascule, Bascule)>)>,
}

/// Jours depuis 1970 du premier jour du mois.
fn jours(an: i64, mois: i64) -> i64 {
    let a = if mois <= 2 { an - 1 } else { an };
    let ere = a.div_euclid(400);
    let de = a - ere * 400;
    let m = (mois + 9) % 12;
    let j = (153 * m + 2) / 5;
    ere * 146097 + de * 365 + de / 4 - de / 100 + j - 719468
}

fn instant(an: i64, b: Bascule, decalage: i64) -> i64 {
    let premier = jours(an, b.mois);
    // 1970-01-01 était un jeudi.
    let mut j = premier + (b.jour - (premier + 4)).rem_euclid(7) + 7 * (b.semaine - 1);
    let fin = jours(an + (b.mois == 12) as i64, b.mois % 12 + 1);
    while j >= fin {
        j -= 7;
    }
    j * 86400 + b.heure - decalage
}

impl Fuseau {
    fn decalage(&self, t: i64) -> i64 {
        let n = self.changements.partition_point(|c| c.0 <= t);
        if n < self.changements.len() {
            return if n == 0 { self.avant } else { self.changements[n - 1].1 };
        }
        let dernier = self.changements.last().map_or(self.avant, |c| c.1);
        let Some((hiver, ete)) = self.suite else { return dernier };
        let Some((ete, debut, fin)) = ete else { return hiver };
        let an = 1970 + (t + hiver).div_euclid(31_556_952);
        let (d, f) = (instant(an, debut, hiver), instant(an, fin, ete));
        let en_ete = if d < f { t >= d && t < f } else { t >= d || t < f };
        if en_ete {
            ete
        } else {
            hiver
        }
    }
}

/// `[+-]hh[:mm[:ss]]` en secondes.
fn heure(s: &mut &str) -> Option<i64> {
    let signe = if let Some(r) = s.strip_prefix('-') {
        *s = r;
        -1
    } else {
        *s = s.strip_prefix('+').unwrap_or(s);
        1
    };
    let mut total = 0;
    for unite in [3600, 60, 1] {
        let n = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
        total += s[..n].parse::<i64>().ok()?.min(1000) * unite;
        *s = &s[n..];
        match s.strip_prefix(':') {
            Some(r) => *s = r,
            None => break,
        }
    }
    Some(signe * total)
}

fn nom(s: &mut &str) -> Option<()> {
    let n = if s.starts_with('<') { s.find('>')? + 1 } else { s.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(s.len()) };
    *s = &s[n..];
    (n > 0).then_some(())
}

fn bascule(s: &mut &str) -> Option<Bascule> {
    *s = s.strip_prefix(",M")?;
    let mut lire = |sep: char| {
        let n = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
        let v = s[..n].parse::<i64>().ok();
        *s = &s[n..];
        *s = s.strip_prefix(sep).unwrap_or(s);
        v
    };
    let (mois, semaine, jour) = (lire('.')?, lire('.')?, lire('/')?);
    let h = if s.starts_with(|c: char| c == '-' || c.is_ascii_digit()) { heure(s)? } else { 7200 };
    ((1..=12).contains(&mois) && (1..=5).contains(&semaine) && jour < 7).then_some(Bascule { mois, semaine, jour, heure: h })
}

/// Chaîne POSIX de la fin d'un fichier, par exemple `CET-1CEST,M3.5.0,M10.5.0/3`.
fn posix(mut s: &str) -> Option<(i64, Option<(i64, Bascule, Bascule)>)> {
    let s = &mut s;
    nom(s)?;
    let hiver = -heure(s)?;
    if nom(s).is_none() {
        return Some((hiver, None));
    }
    let ete = if s.starts_with(',') { hiver + 3600 } else { -heure(s)? };
    let (debut, fin) = (bascule(s)?, bascule(s)?);
    Some((hiver, Some((ete, debut, fin))))
}

/// Lecture d'un fichier TZif (RFC 8536) ; aucune valeur du fichier n'est crue sans contrôle de borne.
fn tzif(o: &[u8]) -> Option<Fuseau> {
    let n = |o: &[u8], i: usize| -> Option<usize> { Some(u32::from_be_bytes(o.get(i..i + 4)?.try_into().ok()?) as usize).filter(|&v| v < 100_000) };
    let entete = |o: &[u8]| -> Option<[usize; 6]> {
        o.starts_with(b"TZif").then_some(())?;
        Some([n(o, 20)?, n(o, 24)?, n(o, 28)?, n(o, 32)?, n(o, 36)?, n(o, 40)?])
    };
    let [utc, std, sauts, temps, types, lettres] = entete(o)?;
    // La seconde partie, sur 64 bits, commence après celle sur 32 bits.
    let o = o.get(44 + temps * 5 + types * 6 + lettres + sauts * 8 + std + utc..)?;
    let [utc, std, sauts, temps, types, lettres] = entete(o)?;
    let dates = o.get(44..44 + temps * 8)?;
    let index = o.get(44 + temps * 8..44 + temps * 9)?;
    let infos = o.get(44 + temps * 9..44 + temps * 9 + types * 6)?;
    let decalage = |i: usize| -> Option<i64> { Some(i32::from_be_bytes(infos.get(i * 6..i * 6 + 4)?.try_into().ok()?) as i64) };
    let mut f = Fuseau { avant: decalage(0)?, ..Default::default() };
    for (k, d) in dates.chunks_exact(8).enumerate() {
        f.changements.push((i64::from_be_bytes(d.try_into().ok()?), decalage(index[k] as usize)?));
    }
    let fin = o.get(44 + temps * 9 + types * 6 + lettres + sauts * 12 + std + utc..)?;
    f.suite = std::str::from_utf8(fin).ok().and_then(|s| posix(s.trim_matches('\n')));
    Some(f)
}

/// Chemin du fichier du fuseau, sans tenir compte de la casse. Le nom vient de la page : chaque morceau
/// n'a que les caractères d'un nom de fuseau et ne commence pas par un point, on ne sort pas de `BASE`.
fn chercher(nom: &str) -> Option<(String, std::path::PathBuf)> {
    if nom.len() > 64 {
        return None;
    }
    let mut chemin = std::path::PathBuf::from(BASE);
    let mut canonique = vec![];
    for m in nom.split('/') {
        if m.is_empty() || m.starts_with('.') || !m.bytes().all(|c| c.is_ascii_alphanumeric() || b"_+-.".contains(&c)) {
            return None;
        }
        let trouve = std::fs::read_dir(&chemin).ok()?.filter_map(|e| e.ok()?.file_name().into_string().ok()).find(|x| x.eq_ignore_ascii_case(m))?;
        chemin.push(&trouve);
        canonique.push(trouve);
    }
    chemin.is_file().then(|| (canonique.join("/"), chemin))
}

thread_local! {
    static FUSEAUX: RefCell<HashMap<String, Option<(String, Rc<Fuseau>)>>> = RefCell::new(HashMap::new());
}

fn fuseau_de(nom: &str) -> Option<(String, Rc<Fuseau>)> {
    FUSEAUX.with(|c| {
        if let Some(f) = c.borrow().get(nom) {
            return f.clone();
        }
        let f = chercher(nom).and_then(|(canonique, chemin)| Some((canonique, Rc::new(tzif(&std::fs::read(chemin).ok()?)?))));
        // Les noms refusés ne sont pas gardés : une page ne doit pas faire grossir ce cache.
        if f.is_some() {
            c.borrow_mut().insert(nom.to_string(), f.clone());
        }
        f
    })
}

/// Nom officiel du fuseau, ou `undefined`.
pub fn fuseau(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let v = a(m, b, n, 0);
    let s = m.rust(v);
    Ok(match fuseau_de(&s) {
        Some((c, _)) => m.t.texte(&c),
        None => INDEF,
    })
}

/// Décalage en secondes du fuseau à l'instant donné, en secondes depuis 1970.
pub fn decalage(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (v, t) = (a(m, b, n, 0), a(m, b, n, 1));
    let s = m.rust(v);
    let t = m.num(t)?;
    Ok(ent(fuseau_de(&s).map_or(0, |f| f.1.decalage(t.clamp(-1e13, 1e13).floor() as i64) as i32)))
}

/// La fonction qui construit `Temporal` à partir des deux natifs ci-dessus.
pub fn charger(m: &mut Vm, _: u32, _: u32, _: bool) -> Res {
    m.evaluer(include_str!("temporal.js"))
}

/// `Intl` : la fonction qui le construit, écrite en JavaScript, partagée avec le pont du navigateur.
pub fn intl(m: &mut Vm, _: u32, _: u32, _: bool) -> Res {
    m.evaluer(concat!("(function(N,O,CLE,G){", include_str!("intl.js"), "\n})"))
}

/// `ShadowRealm` : de même.
pub fn isole_js(m: &mut Vm, _: u32, _: u32, _: bool) -> Res {
    m.evaluer(concat!("(function(N){'use strict';", include_str!("isole.js"), "\n})"))
}

/// Données d'une langue, décompressées à la demande.
pub fn intl_tard(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let v = a(m, b, n, 0);
    let s = m.rust(v);
    let d = crate::fuseaux::langue(s.strip_prefix("intl/").unwrap_or(&s));
    Ok(m.t.texte(&d))
}

/// Décalage d'un fuseau, plus une demie à l'heure d'été ; `NaN` si inconnu.
pub fn intl_fus(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (v, t) = (a(m, b, n, 0), a(m, b, n, 1));
    let s = m.rust(v);
    let t = m.num(t)?;
    Ok(m.t.nombre(crate::fuseaux::decalage(&s, t)))
}

pub fn intl_ici(m: &mut Vm, _: u32, _: u32, _: bool) -> Res {
    Ok(m.t.texte(&crate::fuseaux::ici()))
}
