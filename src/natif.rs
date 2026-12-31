//! Fonctions courantes en Rust. Celles qui rappellent du JavaScript (`map`, `reduce`…) sont des
//! itérations pas à pas : `suite` prépare l'appel suivant, l'interpréteur l'exécute lui-même.
use crate::{agents as ag, partage as pa};
use crate::objets::{self, symbole};
use crate::tas::*;
use crate::texte as tx;
use crate::grand as gr;
use crate::{dates as da, promesse as pr};
use crate::vm::{rac, Res, Vm, CACHEE, ERREURS, SPECIALE};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Genre {
    /// Cadre JavaScript, ou fonction native immédiate.
    Js,
    Appel,
    Applique,
    Map,
    Filter,
    ForEach,
    Reduce,
    Some,
    Every,
    Find,
    FindIndex,
    De,
    MapForEach,
    SetForEach,
    ReflectAppel,
    /// `Reflect.construct`
    Construire,
    /// Fonction rendue par `bind`.
    Liee,
    /// `next`, `throw`, `return` d'un générateur.
    Suivant,
    Leve,
    Retour,
    /// Suite d'une fonction asynchrone.
    Reprise,
}
type F = fn(&mut Vm, u32, u32, bool) -> Res;
pub struct Natif {
    pub nom: &'static str,
    pub sur: Sur,
    pub f: F,
    pub genre: Genre,
}
impl Natif {
    /// Utilisable avec `new`.
    pub fn construit(&self) -> bool {
        self.sur == Sur::Global && self.nom.as_bytes()[0].is_ascii_uppercase() && !matches!(self.nom, "Symbol" | "BigInt")
    }
}
#[derive(Clone, Copy, PartialEq)]
pub enum Sur {
    Global,
    /// Objet global de ce nom.
    Dans(&'static str),
    Proto(usize),
}
pub fn rien(_: &mut Vm, _: u32, _: u32, _: bool) -> Res {
    Ok(INDEF)
}
/// Argument `i`, ou undefined.
#[inline(always)]
pub fn a(m: &Vm, b: u32, n: u32, i: u32) -> V {
    if i < n { m.pl(b + 1 + i) } else { INDEF }
}
/// `this`, qui est un tableau : l'interpréteur l'a vérifié.
fn ce_tableau(m: &mut Vm, b: u32) -> Result<R, ()> {
    let t = m.pl(b);
    if m.t.est(t, k::TAB) { Ok(t) } else { Err(m.erreur("TypeError: not an array")) }
}
/// Le même, pour le modifier.
fn ce_tableau_libre(m: &mut Vm, b: u32) -> Result<R, ()> {
    let t = ce_tableau(m, b)?;
    if m.t.l(t, 0) & (FIGE | INEXT) != 0 { Err(m.erreur("TypeError: Cannot add property, object is not extensible")) } else { Ok(t) }
}
pub fn ce_texte(m: &mut Vm, b: u32) -> Result<R, ()> {
    let t = m.pl(b);
    if matches!(t, INDEF | NUL) {
        return Err(m.erreur("TypeError: String.prototype method called on null or undefined"));
    }
    let t = m.txt(t)?;
    Ok(m.t.plat(t))
}
/// Borne relative (`slice`) ramenée dans 0..=n.
pub fn borne(m: &mut Vm, v: V, n: u32, defaut: u32) -> Result<u32, ()> {
    if v == INDEF {
        return Ok(defaut);
    }
    let x = m.num(v)?;
    let x = if x.is_nan() { 0.0 } else { x.trunc() };
    Ok(if x < 0.0 { (n as f64 + x).max(0.0) } else { x.min(n as f64) } as u32)
}
pub fn joindre(m: &mut Vm, t: R, sep: &str) -> Result<String, ()> {
    let mut o = String::new();
    for i in 0..m.t.l(t, 4) {
        if i > 0 {
            o.push_str(sep)
        }
        let v = m.el(t, i);
        if !matches!(v, TROU | INDEF | NUL) {
            let s = m.txt(v)?;
            o.push_str(&m.rust(s));
            if o.len() > crate::vm::TEXTE_MAX as usize {
                return Err(m.erreur("RangeError: Invalid string length"));
            }
        }
    }
    Ok(o)
}
pub fn etaler(m: &mut Vm, o: R, x: V) -> Result<(), ()> {
    if m.simple(x) {
        let f = m.lire(x, m.rac[rac::S_ITER])?;
        if f == m.rac[rac::ITER_TAB] {
            for i in 0..m.t.l(x, 4) {
                let v = m.el(x, i);
                m.pousser(o, if v == TROU { INDEF } else { v });
            }
            return Ok(());
        }
    }
    let (x, mut n) = objets::iterer(m, x)?;
    while let Ok(v) = objets::iter_suivant(m, x, &mut n)? {
        m.pousser(o, v);
    }
    Ok(())
}
/// `{...x}` et `Object.assign`.
pub fn copier_props(m: &mut Vm, o: R, x: V) -> Result<(), ()> {
    if m.t.est(x, k::OBJ) && m.t.l(x, 0) & GLOBAL == 0 && m.t.l(m.t.l(x, 1), 0) & SPECIALE == 0 {
        let f = m.t.l(x, 1);
        let l = m.cles(f);
        let n = m.t.l(l, 1);
        for i in 0..n as usize {
            let c = m.t.l(l, 2 + i);
            let v = m.propre(x, c).unwrap_or(INDEF);
            m.ecrire(o, c, v)?;
        }
        if n == m.nombre(f) {
            return Ok(());
        }
        for c in objets::cles_enum(m, x)? {
            if m.t.sorte(c) == k::SYM {
                let v = m.lire(x, c)?;
                m.ecrire(o, c, v)?;
            }
        }
        return Ok(());
    }
    for c in objets::cles_enum(m, x)? {
        let v = m.lire(x, c)?;
        m.ecrire(o, c, v)?;
    }
    Ok(())
}
pub fn vals_de(m: &mut Vm, v: &[V]) -> R {
    let l = m.t.vals(v.len() as u32, 0);
    v.iter().enumerate().for_each(|(i, &c)| m.t.e(l, 2 + i, c));
    l
}
/// Clés parcourues par `for…in` : VALS à ne pas modifier.
pub fn cles_heritees(m: &mut Vm, o: V) -> Res {
    if matches!(o, INDEF | NUL) {
        return Ok(m.t.vals(0, 0));
    }
    let simple = m.t.est(o, k::OBJ) && m.t.l(o, 0) & GLOBAL == 0;
    let mut l = if simple { m.cles(m.t.l(o, 1)) } else { let v = objets::cles_de(m, o, false)?; vals_de(m, &v) };
    // Les prototypes de base n'ont rien d'énumérable.
    let mut p = m.proto_de(o);
    while est_ref(p) && p != 0 && m.t.sorte(p) != k::PROXY {
        let q = m.cles(m.t.l(p, 1));
        if m.t.l(q, 1) > 0 {
            let mut v: Vec<R> = (0..m.t.l(l, 1) as usize).map(|i| m.t.l(l, 2 + i)).collect();
            for i in 0..m.t.l(q, 1) as usize {
                let c = m.t.l(q, 2 + i);
                if !v.contains(&c) && !m.a_propre(o, c) {
                    v.push(c)
                }
            }
            l = vals_de(m, &v);
        }
        p = m.proto_de(p);
    }
    Ok(l)
}

// ---- itérations ----
// Fenêtre : 0 this, 1 rappel, 2 this du rappel, 3 résultat, 4 rang, 5 longueur, 6 élément ; 7 : appel.
/// Élément en cours, à l'abri du rappel (sous sa fenêtre).
const GARDEE: u32 = 6;
pub fn rappel_args(g: Genre) -> u32 {
    match g {
        Genre::Reduce => 4,
        Genre::De => 2,
        _ => 3,
    }
}
pub fn commencer(m: &mut Vm, g: Genre, b: u32, n: u32) -> Result<Genre, ()> {
    if g == Genre::De {
        // Array.from : la source devient un tableau, puis `map` si une fonction est donnée.
        let x = a(m, b, n, 0);
        let t = objets::tableau_de(m, x)?;
        m.pw(b, t);
        let f = a(m, b, n, 1);
        m.pw(b + 1, f);
        m.pw(b + 2, INDEF);
        m.pw(b + 3, if f == INDEF { t } else { 0 });
    }
    let t = m.pl(b);
    if matches!(g, Genre::MapForEach | Genre::SetForEach) {
        if !est_collection(m, t, g == Genre::SetForEach) {
            return Err(m.erreur("TypeError: Method forEach called on incompatible receiver"));
        }
        let f = m.pl(b + 1);
        if !m.appelable(f) {
            return Err(m.erreur("TypeError: forEach callback is not a function"));
        }
        if n < 2 {
            m.pw(b + 2, INDEF);
        }
        let tb = m.t.l(t, 3);
        let c = vals_de(m, &[ent(3), t, tb, ent(0)]);
        m.pw(b + 3, c);
        m.pw(b + 4, ent(0));
        return Ok(g);
    }
    ce_tableau(m, b)?;
    let len = m.t.l(t, 4);
    m.pw(b + 4, ent(0));
    m.pw(b + 5, ent(len as i32));
    if g == Genre::De && m.pl(b + 3) != 0 {
        return Ok(g);
    }
    let f = m.pl(b + 1);
    if !m.appelable(f) {
        let s = m.rust(f);
        return Err(m.erreur(&format!("TypeError: {s} is not a function")));
    }
    let r = match g {
        Genre::Map | Genre::De => m.tableau(len),
        Genre::Filter => m.tableau(0),
        Genre::Some => FAUX,
        Genre::Every => VRAI,
        Genre::FindIndex => ent(-1),
        Genre::Reduce => {
            if n >= 2 {
                m.pl(b + 2)
            } else {
                // La première case présente.
                let Some(i) = (0..len).find(|&i| m.el(t, i) != TROU) else {
                    return Err(m.erreur("TypeError: Reduce of empty array with no initial value"));
                };
                m.pw(b + 4, ent(i as i32 + 1));
                m.el(t, i)
            }
        }
        _ => INDEF,
    };
    if g == Genre::Reduce {
        m.pw(b + 2, INDEF);
    }
    m.pw(b + 3, r);
    Ok(g)
}
/// Un pas : range le résultat du rappel précédent, prépare le suivant. `Some` : terminé.
#[inline(always)]
pub fn suite(m: &mut Vm, g: Genre, b: u32, rendu: Option<V>) -> Result<Option<V>, ()> {
    let t = m.pl(b);
    let mut i = val_ent(m.pl(b + 4)) as u32;
    let mut r = m.pl(b + 3);
    if let Some(v) = rendu {
        // `i` désigne encore l'élément qui vient d'être traité.
        match g {
            Genre::Map | Genre::De => m.mettre_el(r, i, v),
            Genre::Filter => {
                if m.vrai(v) {
                    // Le rappel a pu réécrire ses paramètres : relire la valeur mise de côté.
                    m.pousser(r, m.pl(b + GARDEE));
                }
            }
            Genre::Reduce => {
                r = v;
                m.pw(b + 3, v);
            }
            Genre::Some => {
                if m.vrai(v) {
                    return Ok(Some(VRAI));
                }
            }
            Genre::Every => {
                if !m.vrai(v) {
                    return Ok(Some(FAUX));
                }
            }
            Genre::Find => {
                if m.vrai(v) {
                    return Ok(Some(m.pl(b + GARDEE)));
                }
            }
            Genre::FindIndex => {
                if m.vrai(v) {
                    return Ok(Some(ent(i as i32)));
                }
            }
            _ => {}
        }
        i += 1;
    }
    if matches!(g, Genre::MapForEach | Genre::SetForEach) {
        return Ok(match map_avance(m, r) {
            Some((c, v)) => {
                preparer(m, b, 0, &[v, c, t]);
                None
            }
            None => Some(INDEF),
        });
    }
    if g == Genre::De && m.pl(b + 1) == INDEF {
        return Ok(Some(r));
    }
    let n = val_ent(m.pl(b + 5)) as u32;
    while i < n {
        let mut v = m.el(t, i);
        if v == TROU {
            if !matches!(g, Genre::Find | Genre::FindIndex) {
                i += 1;
                continue;
            }
            v = INDEF;
        }
        let ie = ent(i as i32);
        match g {
            Genre::Reduce => preparer(m, b, i, &[r, v, ie, t]),
            Genre::De => preparer(m, b, i, &[v, ie]),
            _ => preparer(m, b, i, &[v, ie, t]),
        }
        return Ok(None);
    }
    if g == Genre::Map {
        m.t.e(r, 4, n);
    }
    Ok(Some(r))
}
#[inline(always)]
fn preparer(m: &mut Vm, b: u32, i: u32, args: &[V]) {
    m.pw(b + 4, ent(i as i32));
    let f = m.pl(b + 1);
    m.pw(b + GARDEE, args[0]);
    m.pw(b + 7, f);
    let c = m.pl(b + 2);
    m.pw(b + 8, c);
    for (j, &v) in args.iter().enumerate() {
        m.pw(b + 9 + j as u32, v);
    }
}

// ---- Map ----
// Table : [têtes : rang ou TROU…, entrées : clé, valeur, suivante…]
/// Entrée suivante d'un parcours [_, map, table, rang]. Une table remplacée désigne la suivante par sa
/// première tête ; le rang y perd les entrées supprimées qui le précédaient.
pub fn map_avance(m: &mut Vm, c: R) -> Option<(V, V)> {
    let t = m.t.l(c, 3);
    let (mut tb, mut i) = (m.t.l(c, 4), val_ent(m.t.l(c, 5)) as u32);
    let ligne = |m: &Vm, tb: R, i: u32| 2 + m.t.l(tb, 1) as usize / 4 + 3 * i as usize;
    while tb != m.t.l(t, 3) {
        if tb == 0 {
            tb = m.t.l(t, 3);
            break;
        }
        i -= (0..i).filter(|&j| m.t.l(tb, ligne(m, tb, j)) == TROU).count() as u32;
        tb = m.t.l(tb, 2);
    }
    m.t.ev(c, 4, tb);
    while i < m.t.l(t, 5) {
        let e = ligne(m, tb, i);
        i += 1;
        let k = m.t.l(tb, e);
        if k != TROU {
            m.t.e(c, 5, ent(i as i32));
            return Some((k, m.t.l(tb, e + 1)));
        }
    }
    m.t.e(c, 5, ent(i as i32));
    None
}
fn entree(m: &Vm, t: R, i: u32) -> usize {
    let tb = m.t.l(t, 3);
    let seaux = m.t.l(tb, 1) as usize / 4;
    2 + seaux + 3 * i as usize
}
/// Empreinte ; le booléen dit qu'elle dépend de l'adresse, donc du dernier ramassage.
fn hacher(m: &mut Vm, v: V) -> (V, u32, bool) {
    if est_ent(v) {
        return (v, (v >> 1).wrapping_mul(0x9e37_79b1) >> 7, false);
    }
    if m.t.est_texte(v) {
        let p = m.t.plat(v);
        return (p, m.t.empreinte(p), false);
    }
    if m.t.est(v, k::BIG) {
        return (v, gr::empreinte(&m.t, v), false);
    }
    if m.t.est(v, k::NUM) {
        let x = m.t.lire_reel(v);
        if x == 0.0 {
            return hacher(m, ent(0));
        }
        let b = x.to_bits();
        return (v, (b ^ (b >> 32)) as u32, false);
    }
    (v, (v >> 3).wrapping_mul(0x9e37_79b1) >> 7, est_ref(v))
}
fn trouver(m: &mut Vm, t: R, c: V) -> (V, u32, bool, Option<usize>) {
    if m.t.l(t, 6) & 1 != 0 && m.t.l(t, 6) >> 1 != m.t.epoque & 0x7fff_ffff {
        retabler(m, t);
    }
    let (c, h, adr) = hacher(m, c);
    let tb = m.t.l(t, 3);
    if tb == 0 {
        return (c, h, adr, None);
    }
    let seaux = m.t.l(tb, 1) / 4;
    let mut i = m.t.l(tb, 2 + (h & (seaux - 1)) as usize);
    while i != TROU {
        let e = entree(m, t, val_ent(i) as u32);
        let q = m.t.l(tb, e);
        if m.strict(q, c) || (q != TROU && m.reel_de(q).is_some_and(f64::is_nan) && m.reel_de(c).is_some_and(f64::is_nan)) {
            return (c, h, adr, Some(e));
        }
        i = m.t.l(tb, e + 2);
    }
    (c, h, adr, None)
}
/// Refait la table : agrandissement, entrées supprimées, adresses changées.
fn retabler(m: &mut Vm, t: R) {
    let (vt, n, viv) = (m.t.l(t, 3), m.t.l(t, 5), m.t.l(t, 4));
    let seaux = ((viv + 1) * 2).next_power_of_two().max(8);
    let mut l = vec![];
    if vt != 0 {
        for i in 0..n {
            let e = entree(m, t, i);
            if m.t.l(vt, e) != TROU {
                l.push((m.t.l(vt, e), m.t.l(vt, e + 1)));
            }
        }
    }
    let nt = m.t.vals(seaux * 4, TROU);
    if vt != 0 {
        m.t.ev(vt, 2, nt);
    }
    m.t.ev(t, 3, nt);
    m.t.e(t, 5, 0);
    m.t.e(t, 6, 0);
    for (c, v) in l {
        let (c, h, adr) = hacher(m, c);
        inserer(m, t, c, v, h, adr);
    }
}
fn inserer(m: &mut Vm, t: R, c: V, v: V, h: u32, adr: bool) {
    let (tb, n) = (m.t.l(t, 3), m.t.l(t, 5));
    let s = 2 + (h & (m.t.l(tb, 1) / 4 - 1)) as usize;
    let e = entree(m, t, n);
    m.t.ev(tb, e, c);
    m.t.ev(tb, e + 1, v);
    m.t.e(tb, e + 2, m.t.l(tb, s));
    m.t.e(tb, s, ent(n as i32));
    m.t.e(t, 5, n + 1);
    if adr {
        m.t.e(t, 6, m.t.epoque << 1 | 1);
    }
}
/// `Map` et `Set` partagent leur cellule ; le bit `ENSEMBLE` les distingue.
pub fn est_collection(m: &Vm, t: V, ensemble: bool) -> bool {
    m.t.est(t, k::MAP) && (m.t.l(t, 0) & ENSEMBLE != 0) == ensemble
}
fn cette(m: &mut Vm, b: u32, ensemble: bool) -> Result<R, ()> {
    let t = m.pl(b);
    if est_collection(m, t, ensemble) { Ok(t) } else { Err(m.erreur(if ensemble { "TypeError: Method Set.prototype called on incompatible receiver" } else { "TypeError: Method Map.prototype called on incompatible receiver" })) }
}
fn map_set(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let t = cette(m, b, false)?;
    inscrire(m, b, n, t)
}
fn inscrire(m: &mut Vm, b: u32, n: u32, t: R) -> Res {
    let (c, v) = (a(m, b, n, 0), a(m, b, n, 1));
    let (c, h, adr, e) = trouver(m, t, c);
    if let Some(e) = e {
        let tb = m.t.l(t, 3);
        m.t.ev(tb, e + 1, v);
        return Ok(t);
    }
    let tb = m.t.l(t, 3);
    if tb == 0 || m.t.l(t, 5) >= m.t.l(tb, 1) / 4 {
        retabler(m, t);
    }
    inserer(m, t, c, v, h, adr);
    m.t.e(t, 4, m.t.l(t, 4) + 1);
    Ok(t)
}
fn map_get(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let t = cette(m, b, false)?;
    let c = a(m, b, n, 0);
    Ok(trouver(m, t, c).3.map_or(INDEF, |e| m.t.l(m.t.l(t, 3), e + 1)))
}
fn map_has(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    coll_has(m, b, n, false)
}
fn set_has(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    coll_has(m, b, n, true)
}
fn coll_has(m: &mut Vm, b: u32, n: u32, ensemble: bool) -> Res {
    let t = cette(m, b, ensemble)?;
    let c = a(m, b, n, 0);
    Ok(bool_v(trouver(m, t, c).3.is_some()))
}
fn map_delete(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    coll_delete(m, b, n, false)
}
fn set_delete(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    coll_delete(m, b, n, true)
}
fn coll_delete(m: &mut Vm, b: u32, n: u32, ensemble: bool) -> Res {
    let t = cette(m, b, ensemble)?;
    let c = a(m, b, n, 0);
    let Some(e) = trouver(m, t, c).3 else { return Ok(FAUX) };
    let tb = m.t.l(t, 3);
    m.t.e(tb, e, TROU);
    m.t.e(tb, e + 1, INDEF);
    m.t.e(t, 4, m.t.l(t, 4) - 1);
    Ok(VRAI)
}
fn map_vide(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    coll_vide(m, b, false)
}
fn set_vide(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    coll_vide(m, b, true)
}
fn coll_vide(m: &mut Vm, b: u32, ensemble: bool) -> Res {
    let t = cette(m, b, ensemble)?;
    for i in 0..m.t.l(t, 5) {
        let e = entree(m, t, i);
        let tb = m.t.l(t, 3);
        m.t.e(tb, e, TROU);
        m.t.e(tb, e + 1, INDEF);
    }
    m.t.e(t, 4, 0);
    if m.t.l(t, 3) != 0 {
        retabler(m, t);
    }
    Ok(INDEF)
}
fn map_taille(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    coll_taille(m, b, false)
}
fn set_taille(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    coll_taille(m, b, true)
}
fn coll_taille(m: &mut Vm, b: u32, ensemble: bool) -> Res {
    let t = cette(m, b, ensemble)?;
    Ok(ent(m.t.l(t, 4) as i32))
}
fn set_add(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let v = a(m, b, n, 0);
    m.pw(b + 1, v);
    m.pw(b + 2, v);
    let t = cette(m, b, true)?;
    inscrire(m, b, 2, t)
}
fn map_neuve(m: &mut Vm, b: u32, n: u32, neuf: bool, forme: usize) -> Res {
    if !neuf {
        return Err(m.erreur("TypeError: Constructor requires 'new'"));
    }
    let r = m.t.neuf(k::MAP, 8);
    if forme == rac::F_SET {
        let h = m.t.l(r, 0);
        m.t.e(r, 0, h | ENSEMBLE);
    }
    m.t.e(r, 1, m.rac[forme]);
    (2..8).for_each(|i| m.t.e(r, i, 0));
    let x = a(m, b, n, 0);
    remplir_collection(m, b, r, x, forme == rac::F_SET)?;
    Ok(r)
}
/// Ferme l'itérateur `x` après une erreur, qui reste celle qu'on lance.
fn fermer_iterateur(m: &mut Vm, x: V) {
    let e = m.rac[rac::LEVE];
    if m.t.est_objet(x) {
        if let Ok(f) = m.lire_nom(x, "return") {
            if m.appelable(f) {
                let _ = m.appeler(f, x, &[]);
            }
        }
    }
    m.rac[rac::LEVE] = e;
}
/// Ajoute à la collection `r` ce que rend `x`. `b` est la base du cadre, réemployée pour les ajouts.
pub fn remplir_collection(m: &mut Vm, b: u32, r: R, x: V, ensemble: bool) -> Result<(), ()> {
    if !matches!(x, INDEF | NUL) {
        // `set` ou `add` redéfini (sous-classe, prototype retouché) : c'est lui qui remplit.
        let ajout = m.lire_nom(r, if ensemble { "add" } else { "set" })?;
        let code = if m.t.est(ajout, k::FON) { m.t.l(ajout, 3) } else { INDEF };
        let d_origine = est_ent(code) && NATIFS.get(val_ent(code) as usize).is_some_and(|x| x.nom == if ensemble { "add" } else { "set" });
        if !d_origine && !m.appelable(ajout) {
            return Err(m.erreur("TypeError: adder is not a function"));
        }
        let (x, mut s) = objets::iterer(m, x)?;
        while let Ok(v) = objets::iter_suivant(m, x, &mut s)? {
            let (c, v) = if ensemble {
                (v, v)
            } else if m.t.est(v, k::TAB) && m.simple(v) && m.t.l(v, 0) & PERCE == 0 {
                let l = [m.el(v, 0), m.el(v, 1)].map(|x| if x == TROU { INDEF } else { x });
                (l[0], l[1])
            } else {
                let paire = if m.t.est_objet(v) {
                    m.lire_nom(v, "0").and_then(|c| Ok((c, m.lire_nom(v, "1")?)))
                } else {
                    Err(m.erreur("TypeError: Iterator value is not an entry object"))
                };
                match paire {
                    Ok(p) => p,
                    Err(()) => return Err(fermer_iterateur(m, x)),
                }
            };
            if d_origine {
                m.pw(b, r);
                m.pw(b + 1, c);
                m.pw(b + 2, v);
                inscrire(m, b, 2, r)?;
            } else if let Err(()) = m.appeler(ajout, r, &[if ensemble { v } else { c }, v][..if ensemble { 1 } else { 2 }]) {
                return Err(fermer_iterateur(m, x));
            }
        }
    }
    Ok(())
}
fn map_ctor(m: &mut Vm, b: u32, n: u32, neuf: bool) -> Res {
    map_neuve(m, b, n, neuf, rac::F_MAP)
}
fn set_ctor(m: &mut Vm, b: u32, n: u32, neuf: bool) -> Res {
    map_neuve(m, b, n, neuf, rac::F_SET)
}

// ---- tableaux, textes ----
fn est_tableau(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let mut o = a(m, b, n, 0);
    while m.t.est(o, k::PROXY) {
        o = m.t.l(o, 3);
    }
    Ok(bool_v((m.t.est(o, k::TAB) && m.t.l(o, 0) & ARGS == 0) || o == m.rac[rac::P_TAB]))
}
fn tab_ctor(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    if let Some(x) = (n == 1).then(|| m.reel_de(m.pl(b + 1))).flatten() {
        let l = x as u32;
        if l as f64 != x {
            return Err(m.erreur("RangeError: Invalid array length"));
        }
        let t = m.tableau(l.min(1 << 16));
        m.t.e(t, 4, l);
        return Ok(t);
    }
    let t = m.tableau(n);
    (0..n).for_each(|i| m.pousser(t, m.pl(b + 1 + i)));
    Ok(t)
}
fn push(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let t = ce_tableau_libre(m, b)?;
    (0..n).for_each(|i| m.pousser(t, m.pl(b + 1 + i)));
    Ok(ent(m.t.l(t, 4) as i32))
}
fn pop(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    let t = ce_tableau_libre(m, b)?;
    let n = m.t.l(t, 4);
    if n == 0 {
        return Ok(INDEF);
    }
    let v = m.el(t, n - 1);
    if v != TROU {
        m.t.e(m.t.l(t, 3), 1 + n as usize, TROU);
    }
    m.t.e(t, 4, n - 1);
    Ok(if v == TROU { INDEF } else { v })
}
fn slice(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (x, d, f) = (m.pl(b), a(m, b, n, 0), a(m, b, n, 1));
    if !m.t.est(x, k::TAB) {
        let s = ce_texte(m, b)?;
        let l = m.t.l(s, 1);
        let (d, f) = (borne(m, d, l, 0)?, borne(m, f, l, l)?);
        return Ok(sous_texte(m, s, d, f.max(d)));
    }
    let l = m.t.l(x, 4);
    let (d, f) = (borne(m, d, l, 0)?, borne(m, f, l, l)?);
    let t = m.tableau(f.saturating_sub(d));
    (d..f).for_each(|i| m.pousser(t, m.el(x, i)));
    Ok(t)
}
pub fn sous_texte(m: &mut Vm, s: R, d: u32, f: u32) -> R {
    if m.t.sorte(s) == k::T8 {
        let b = m.t.oct(s)[d as usize..f as usize].to_vec();
        m.t.texte8(&b)
    } else {
        let u = m.t.uni(s)[d as usize..f as usize].to_vec();
        m.t.texte16(&u)
    }
}
fn concat(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let x = ce_tableau(m, b)?;
    let t = m.tableau(m.t.l(x, 4));
    for i in 0..=n {
        let y = m.pl(b + i);
        if m.t.est(y, k::TAB) && m.t.l(y, 0) & ARGS == 0 {
            (0..m.t.l(y, 4)).for_each(|j| m.pousser(t, m.el(y, j)));
        } else if m.t.est(y, k::PROXY) && m.t.est(m.t.l(y, 3), k::TAB) {
            let y = objets::en_tableau(m, y)?;
            (0..m.t.l(y, 4)).for_each(|j| m.pousser(t, m.el(y, j)));
        } else {
            m.pousser(t, y);
        }
    }
    Ok(t)
}
fn index_of(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (x, y) = (ce_tableau(m, b)?, a(m, b, n, 0));
    let l = m.t.l(x, 4);
    let d = a(m, b, n, 1);
    for i in borne(m, d, l, 0)?..l {
        let v = m.el(x, i);
        if v != TROU && m.strict(v, y) {
            return Ok(ent(i as i32));
        }
    }
    Ok(ent(-1))
}
fn last_index_of(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (x, y) = (ce_tableau(m, b)?, a(m, b, n, 0));
    let l = m.t.l(x, 4) as i64;
    let d = if n > 1 { val_ent(a(m, b, n, 1)) as i64 } else { l - 1 };
    let d = if d < 0 { l + d } else { d.min(l - 1) };
    for i in (0..(d + 1).max(0) as u32).rev() {
        let v = m.el(x, i);
        if v != TROU && m.strict(v, y) {
            return Ok(ent(i as i32));
        }
    }
    Ok(ent(-1))
}
fn includes(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (x, y) = (ce_tableau(m, b)?, a(m, b, n, 0));
    let nan = m.reel_de(y).is_some_and(f64::is_nan);
    let l = m.t.l(x, 4);
    let d = a(m, b, n, 1);
    for i in borne(m, d, l, 0)?..l {
        let v = m.el(x, i);
        let v = if v == TROU { INDEF } else { v };
        if m.strict(v, y) || (nan && m.reel_de(v).is_some_and(f64::is_nan)) {
            return Ok(VRAI);
        }
    }
    Ok(FAUX)
}
/// Remplace `retires` éléments à partir de `d`.
fn remplacer(m: &mut Vm, t: R, d: u32, retires: u32, ajouts: &[V]) {
    let n = m.t.l(t, 4);
    let (na, nn) = (ajouts.len() as u32, n - retires + ajouts.len() as u32);
    if na <= retires {
        ajouts.iter().enumerate().for_each(|(i, &v)| m.mettre_el(t, d + i as u32, v));
        if na < retires {
            let e = m.t.l(t, 3);
            for i in d + retires..n {
                let v = m.el(t, i);
                m.t.ev(e, 2 + (i - retires + na) as usize, v);
            }
            for i in nn..n.min(m.t.l(e, 1)) {
                m.t.e(e, 2 + i as usize, TROU);
            }
        }
    } else {
        if nn > 0 {
            m.mettre_el(t, nn - 1, TROU);
        }
        for i in (d + retires..n).rev() {
            let v = m.el(t, i);
            m.mettre_el(t, i + na - retires, v);
        }
        ajouts.iter().enumerate().for_each(|(i, &v)| m.mettre_el(t, d + i as u32, v));
    }
    m.t.e(t, 4, nn);
}
fn splice(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let t = ce_tableau_libre(m, b)?;
    let l = m.t.l(t, 4);
    let (d, c) = (a(m, b, n, 0), a(m, b, n, 1));
    let d = borne(m, d, l, 0)?;
    let c = if n == 0 { 0 } else if n == 1 { l - d } else { let x = m.num(c)?; if x > 0.0 { x.min((l - d) as f64) as u32 } else { 0 } };
    let r = m.tableau(c);
    (d..d + c).for_each(|i| m.pousser(r, m.el(t, i)));
    let v: Vec<V> = (2..n).map(|i| a(m, b, n, i)).collect();
    remplacer(m, t, d, c, &v);
    Ok(r)
}
fn shift(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    let t = ce_tableau_libre(m, b)?;
    if m.t.l(t, 4) == 0 {
        return Ok(INDEF);
    }
    let v = m.el(t, 0);
    remplacer(m, t, 0, 1, &[]);
    Ok(if v == TROU { INDEF } else { v })
}
fn unshift(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let t = ce_tableau_libre(m, b)?;
    let v: Vec<V> = (0..n).map(|i| a(m, b, n, i)).collect();
    remplacer(m, t, 0, 0, &v);
    Ok(ent(m.t.l(t, 4) as i32))
}
fn fill(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let t = ce_tableau_libre(m, b)?;
    let l = m.t.l(t, 4);
    let (v, d, f) = (a(m, b, n, 0), a(m, b, n, 1), a(m, b, n, 2));
    for i in borne(m, d, l, 0)?..borne(m, f, l, l)? {
        m.mettre_el(t, i, v);
    }
    Ok(t)
}
/// Tri par fusion, stable, qui supporte un ordre incohérent.
fn trier(m: &mut Vm, v: &mut [V], f: V) -> Result<(), ()> {
    let n = v.len();
    let mut w = v.to_vec();
    let mut pas = 1;
    let mut src: &mut [V] = v;
    let mut dst: &mut [V] = &mut w;
    let mut tours = 0;
    while pas < n {
        for d in (0..n).step_by(2 * pas) {
            let (mi, fi) = ((d + pas).min(n), (d + 2 * pas).min(n));
            let (mut i, mut j) = (d, mi);
            for x in dst[d..fi].iter_mut() {
                let gauche = j >= fi || (i < mi && {
                    let r = m.appeler(f, INDEF, &[src[i], src[j]])?;
                    let r = if est_ent(r) { val_ent(r) as f64 } else { m.num(r)? };
                    !(r > 0.0)
                });
                *x = if gauche { i += 1; src[i - 1] } else { j += 1; src[j - 1] };
            }
        }
        std::mem::swap(&mut src, &mut dst);
        pas *= 2;
        tours += 1;
    }
    if tours % 2 == 1 {
        dst.copy_from_slice(src);
    }
    Ok(())
}
fn sort(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let t = ce_tableau_libre(m, b)?;
    let f = a(m, b, n, 0);
    if f != INDEF && !m.appelable(f) {
        return Err(m.erreur("TypeError: The comparison function must be either a function or undefined"));
    }
    let l = m.t.l(t, 4);
    let tous: Vec<V> = (0..l).map(|i| m.el(t, i)).collect();
    let mut v: Vec<V> = tous.iter().copied().filter(|&x| x != TROU && x != INDEF).collect();
    let indef = tous.iter().filter(|&&x| x == INDEF).count();
    if f == INDEF {
        let mut c = vec![];
        for &x in &v {
            let s = m.txt(x)?;
            let s = m.t.plat(s);
            let u: Vec<u16> = if m.t.sorte(s) == k::T8 { m.t.oct(s).iter().map(|&c| c as u16).collect() } else { m.t.uni(s).to_vec() };
            c.push((u, x));
        }
        c.sort_by(|a, b| a.0.cmp(&b.0));
        v = c.into_iter().map(|x| x.1).collect();
    } else {
        trier(m, &mut v, f)?;
    }
    let nv = v.len();
    v.extend(std::iter::repeat_n(INDEF, indef));
    v.resize(l as usize, TROU);
    debug_assert!(nv <= l as usize);
    // Le comparateur a pu raccourcir le tableau.
    for (i, x) in v.into_iter().enumerate() {
        m.mettre_el(t, i as u32, x);
    }
    m.t.e(t, 4, l);
    Ok(t)
}
fn join(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let t = ce_tableau(m, b)?;
    let s = a(m, b, n, 0);
    let s = if s == INDEF { ",".into() } else { let s = m.txt(s)?; m.rust(s) };
    let r = joindre(m, t, &s)?;
    Ok(m.t.texte(&r))
}
fn reverse(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    let t = ce_tableau_libre(m, b)?;
    let n = m.t.l(t, 4);
    let v: Vec<V> = (0..n).map(|i| m.el(t, i)).collect();
    v.into_iter().rev().enumerate().for_each(|(i, v)| m.mettre_el(t, i as u32, v));
    Ok(t)
}
fn char_code(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let s = ce_texte(m, b)?;
    let i = a(m, b, n, 0);
    let i = if i == INDEF { 0.0 } else { m.num(i)?.trunc() };
    let i = if i.is_nan() { 0.0 } else { i };
    if !(i >= 0.0 && i < m.t.l(s, 1) as f64) {
        return Ok(m.t.reel(f64::NAN));
    }
    Ok(ent(if m.t.sorte(s) == k::T8 { m.t.oct(s)[i as usize] as i32 } else { m.t.uni(s)[i as usize] as i32 }))
}
pub fn ceci_simple(m: &mut Vm, b: u32) -> V {
    let v = m.pl(b);
    if m.t.est(v, k::OBJ) { m.propre(v, m.rac[rac::S_INTERNE]).unwrap_or(v) } else { v }
}
fn string(m: &mut Vm, b: u32, n: u32, neuf: bool) -> Res {
    let v = if n == 0 {
        m.rac[rac::T_VIDE]
    } else {
        let v = m.pl(b + 1);
        if m.t.est(v, k::SYM) && !neuf {
            let s = m.rust(m.t.l(v, 2));
            let s = if m.t.l(v, 2) == INDEF { "Symbol()".into() } else { format!("Symbol({s})") };
            return Ok(m.t.texte(&s));
        }
        m.txt(v)?
    };
    Ok(if neuf { objets::emballer(m, v) } else { v })
}
fn number(m: &mut Vm, b: u32, n: u32, neuf: bool) -> Res {
    let x = if n == 0 { ent(0) } else { m.primitif(m.pl(b + 1), 1)? };
    let x = if m.t.est(x, k::BIG) { gr::en_reel(&gr::lire(&m.t, x)) } else { m.num(x)? };
    let v = m.t.nombre(x);
    Ok(if neuf { objets::emballer(m, v) } else { v })
}
fn boolean(m: &mut Vm, b: u32, n: u32, neuf: bool) -> Res {
    let v = a(m, b, n, 0);
    let v = bool_v(m.vrai(v));
    Ok(if neuf { objets::emballer(m, v) } else { v })
}
fn error(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let s = a(m, b, n, 0);
    let s = if s == INDEF { s } else { m.txt(s)? };
    let d = m.t.l(m.pl(b - 1), 4);
    let p = m.rac[if est_ent(d) { rac::P_ERRS + val_ent(d) as usize } else { rac::P_ERR }];
    let o = m.objet_erreur(p, s);
    let c = a(m, b, n, 1);
    if m.t.est_objet(c) {
        let k = m.nom("cause");
        if objets::dans(m, c, k)? {
            let v = m.lire(c, k)?;
            m.definir(o, k, v, CACHEE);
        }
    }
    Ok(o)
}
fn symbol(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let d = a(m, b, n, 0);
    let d = if d == INDEF { d } else { m.txt(d)? };
    Ok(symbole(m, d, false))
}
fn symbol_for(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let c = a(m, b, n, 0);
    let c = m.txt(c)?;
    let c = m.t.atome(c);
    let l = m.rac[rac::SYMS];
    let cap = m.t.l(l, 1) as usize;
    for i in 0..cap {
        let s = m.t.l(l, 2 + i);
        if s == TROU {
            let r = symbole(m, c, false);
            m.t.ev(l, 2 + i, r);
            return Ok(r);
        }
        if m.t.l(s, 2) == c {
            return Ok(s);
        }
    }
    let g = m.t.vals(cap as u32 * 2, TROU);
    (0..cap).for_each(|i| m.t.ev(g, 2 + i, m.t.l(l, 2 + i)));
    m.rac[rac::SYMS] = g;
    let r = symbole(m, c, false);
    m.t.ev(g, 2 + cap, r);
    Ok(r)
}
fn print(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let s = a(m, b, n, 0);
    let s = m.rust(s);
    println!("{s}");
    Ok(INDEF)
}
fn maintenant(m: &mut Vm, _: u32, _: u32, _: bool) -> Res {
    let x = m.debut.elapsed().as_secs_f64() * 1e3;
    Ok(m.t.nombre(x))
}
macro_rules! maths {
    ($($n:ident $f:expr;)*) => {$(fn $n(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
        let x = a(m, b, n, 0);
        let x = m.num(x)?;
        let f: fn(f64) -> f64 = $f;
        Ok(m.t.nombre(f(x)))
    })*};
}
maths! {
    m_sin f64::sin; m_cos f64::cos; m_tan f64::tan; m_asin f64::asin; m_acos f64::acos; m_atan f64::atan;
    m_sinh f64::sinh; m_cosh f64::cosh; m_tanh f64::tanh; m_asinh f64::asinh; m_acosh f64::acosh; m_atanh f64::atanh;
    m_exp f64::exp; m_expm1 f64::exp_m1; m_log f64::ln; m_log2 f64::log2; m_log10 f64::log10; m_log1p f64::ln_1p; m_cbrt f64::cbrt;
    m_sign |x| if x == 0.0 || x.is_nan() { x } else { x.signum() };
    m_fround |x| x as f32 as f64;
    m_clz32 |x| (Vm::i32_de(x) as u32).leading_zeros() as f64;
    m_floor f64::floor;
    m_ceil f64::ceil;
    m_round |x| { let f = x.floor(); let r = if x - f >= 0.5 { f + 1.0 } else { f }; if r == 0.0 && x.is_sign_negative() { -0.0 } else { r } };
    m_trunc f64::trunc;
    m_abs f64::abs;
    m_sqrt f64::sqrt;
}
fn m_max(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let mut r = f64::NEG_INFINITY;
    for i in 0..n {
        let x = m.num(m.pl(b + 1 + i))?;
        // `+0` l'emporte sur `-0`.
        r = if x.is_nan() || r.is_nan() { f64::NAN } else if x > r || (x == r && r.is_sign_negative()) { x } else { r };
    }
    Ok(m.t.nombre(r))
}
fn m_min(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let mut r = f64::INFINITY;
    for i in 0..n {
        let x = m.num(m.pl(b + 1 + i))?;
        r = if x.is_nan() || r.is_nan() { f64::NAN } else if x < r || (x == r && x.is_sign_negative()) { x } else { r };
    }
    Ok(m.t.nombre(r))
}

fn m_f16round(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let x = a(m, b, n, 0);
    let x = m.num(x)?;
    Ok(m.t.nombre(crate::vues::de_f16(crate::vues::en_f16(x))))
}
/// `Math.sumPrecise` sur un tableau de nombres : somme exacte, arrondie une seule fois.
fn sommer(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let l = a(m, b, n, 0);
    let (mut plus, mut moins, mut nan, mut zero_neg) = (false, false, false, true);
    // En multiples de 2^-1074, la plus petite valeur représentable.
    let mut s = num_bigint::BigInt::from(0);
    for i in 0..m.t.l(l, 4) {
        let v = m.el(l, i);
        let x = m.num(v)?;
        zero_neg &= x == 0.0 && x.is_sign_negative();
        if x.is_nan() {
            nan = true;
        } else if x == f64::INFINITY {
            plus = true;
        } else if x == f64::NEG_INFINITY {
            moins = true;
        } else {
            let bits = x.to_bits();
            let e = (bits >> 52 & 0x7ff) as u32;
            let f = bits & 0xf_ffff_ffff_ffff;
            let (mantisse, e) = if e == 0 { (f, 0) } else { (f | 1 << 52, e - 1) };
            let t = num_bigint::BigInt::from(mantisse) << e;
            if x < 0.0 { s -= t } else { s += t }
        }
    }
    let r = if nan || (plus && moins) {
        f64::NAN
    } else if plus {
        f64::INFINITY
    } else if moins {
        f64::NEG_INFINITY
    } else if zero_neg {
        -0.0
    } else {
        arrondir(&s)
    };
    Ok(m.t.nombre(r))
}
/// `s * 2^-1074` au plus proche, les demis vers le pair.
fn arrondir(s: &num_bigint::BigInt) -> f64 {
    let grand = s.magnitude();
    let bits = grand.bits();
    let signe = if s.sign() == num_bigint::Sign::Minus { 1u64 << 63 } else { 0 };
    if bits <= 53 {
        // Dénormalisés et petits nombres : les bits sont ceux du réel.
        return f64::from_bits(signe | u64::try_from(grand).unwrap_or(0));
    }
    let coupe = bits - 53;
    let haut = u64::try_from(grand >> coupe).unwrap_or(0);
    let moitie = grand.bit(coupe - 1);
    let reste = grand.trailing_zeros().is_some_and(|z| z < coupe - 1);
    let q = haut + (moitie && (reste || haut & 1 != 0)) as u64;
    // Exposant : le bit implicite de `q` s'y ajoute, une retenue passe au suivant.
    let x = (coupe << 52) + q;
    f64::from_bits(signe | x.min(f64::INFINITY.to_bits()))
}
fn m_atan2(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (y, x) = (a(m, b, n, 0), a(m, b, n, 1));
    let r = m.num(y)?.atan2(m.num(x)?);
    Ok(m.t.nombre(r))
}
fn m_pow(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (x, y) = (a(m, b, n, 0), a(m, b, n, 1));
    let (x, y) = (m.num(x)?, m.num(y)?);
    let r = if y.is_nan() || (x.abs() == 1.0 && y.is_infinite()) { f64::NAN } else { x.powf(y) };
    Ok(m.t.nombre(r))
}
fn m_hypot(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let mut r = 0f64;
    for i in 0..n {
        r = r.hypot(m.num(m.pl(b + 1 + i))?);
    }
    Ok(m.t.nombre(r))
}
fn m_imul(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (x, y) = (a(m, b, n, 0), a(m, b, n, 1));
    let r = Vm::i32_de(m.num(x)?).wrapping_mul(Vm::i32_de(m.num(y)?));
    Ok(m.t.nombre(r as f64))
}
fn m_random(m: &mut Vm, _: u32, _: u32, _: bool) -> Res {
    m.alea ^= m.alea << 13;
    m.alea ^= m.alea >> 7;
    m.alea ^= m.alea << 17;
    let x = (m.alea >> 11) as f64 / (1u64 << 53) as f64;
    Ok(m.t.nombre(x))
}

const fn n(sur: Sur, nom: &'static str, f: F) -> Natif {
    Natif { nom, sur, f, genre: Genre::Js }
}
const fn it(sur: Sur, nom: &'static str, genre: Genre) -> Natif {
    Natif { nom, sur, f: rien, genre }
}
use Sur::*;
pub const PT: Sur = Proto(rac::P_TAB);
const PS: Sur = Proto(rac::P_TXT);
const PO: Sur = Proto(rac::P_OBJ);
const PM: Sur = Proto(rac::P_MAP);
const PE: Sur = Proto(rac::P_SET);
const PF: Sur = Proto(rac::P_FON);
const PN: Sur = Proto(rac::P_NUM);
const PR: Sur = Proto(rac::P_REGEX);
const PP: Sur = Proto(rac::P_PROMESSE);
const OB: Sur = Dans("Object");
const RE: Sur = Dans("Reflect");
const MA: Sur = Dans("Math");
/// Réservé à `base.js`.
const IN: Sur = Dans("__interne");
use crate::objets as ob;
use crate::modules as md;
use crate::vues as vu;
/// L'ordre fait partie du format des images : ajouter à la fin, sinon changer leur numéro.
pub static NATIFS: &[Natif] = &[
    n(Global, "print", print), n(Global, "__now", maintenant), n(Global, "Object", ob::ctor), n(Global, "Array", tab_ctor),
    n(Global, "Map", map_ctor), n(Global, "String", string), n(Global, "Number", number), n(Global, "Boolean", boolean),
    n(Global, "Error", error), n(Global, "Symbol", symbol), n(Global, "Function", tx::fonction), n(Global, "Set", set_ctor),
    n(Global, "RegExp", tx::regex_ctor), n(Global, "Date", da::ctor), n(Global, "Proxy", ob::proxy_ctor), n(Global, "eval", tx::eval),
    n(Global, "parseInt", tx::parse_int), n(Global, "parseFloat", tx::parse_float), n(Global, "isNaN", tx::is_nan), n(Global, "isFinite", tx::is_finite),
    n(Global, "encodeURIComponent", tx::enc_comp), n(Global, "encodeURI", tx::enc_uri), n(Global, "decodeURIComponent", tx::dec_comp),
    n(Global, "decodeURI", tx::dec_uri), n(Global, "escape", tx::escape), n(Global, "unescape", tx::unescape), n(Global, "queueMicrotask", pr::microtache),
    n(OB, "keys", ob::keys), n(OB, "is", ob::is), n(OB, "assign", ob::assign), n(OB, "create", ob::create), n(OB, "getPrototypeOf", ob::get_proto),
    n(OB, "values", ob::values), n(OB, "entries", ob::entries), n(OB, "getOwnPropertyNames", ob::noms), n(OB, "getOwnPropertySymbols", ob::symboles),
    n(OB, "getOwnPropertyDescriptor", ob::descriptor), n(OB, "defineProperty", ob::define), n(OB, "freeze", ob::freeze), n(OB, "seal", ob::seal),
    n(OB, "preventExtensions", ob::prevent), n(OB, "isFrozen", ob::is_frozen), n(OB, "isSealed", ob::is_sealed), n(OB, "isExtensible", ob::is_extensible),
    n(OB, "setPrototypeOf", ob::set_proto), n(OB, "hasOwn", ob::has_own),
    n(PO, "hasOwnProperty", ob::has_own_), n(PO, "toString", ob::to_string), n(PO, "isPrototypeOf", ob::est_proto), n(PO, "propertyIsEnumerable", ob::enumerable),
    n(PO, "valueOf", ob::en_objet), n(PO, "toLocaleString", tx::en_texte),
    n(Dans("Array"), "isArray", est_tableau), n(Dans("Symbol"), "for", symbol_for), n(Dans("Symbol"), "keyFor", ob::cle_de_symbole),
    it(PF, "call", Genre::Appel), it(PF, "apply", Genre::Applique), n(PF, "bind", ob::bind), n(PF, "toString", ob::fon_texte),
    n(PT, "push", push), n(PT, "pop", pop), n(PT, "slice", slice), n(PT, "concat", concat), n(PT, "indexOf", index_of), n(PT, "lastIndexOf", last_index_of),
    n(PT, "includes", includes), n(PT, "splice", splice), n(PT, "shift", shift), n(PT, "unshift", unshift), n(PT, "fill", fill), n(PT, "sort", sort),
    n(PT, "join", join), n(PT, "reverse", reverse), it(PT, "map", Genre::Map), it(PT, "filter", Genre::Filter),
    it(PT, "forEach", Genre::ForEach), it(PT, "reduce", Genre::Reduce), it(PT, "some", Genre::Some), it(PT, "every", Genre::Every),
    it(PT, "find", Genre::Find), it(PT, "findIndex", Genre::FindIndex),
    n(PM, "set", map_set), n(PM, "get", map_get), n(PM, "has", map_has), n(PM, "delete", map_delete), n(PM, "clear", map_vide), it(PM, "forEach", Genre::MapForEach),
    n(PE, "add", set_add), n(PE, "has", set_has), n(PE, "delete", set_delete), n(PE, "clear", set_vide), it(PE, "forEach", Genre::SetForEach),
    n(PM, "\0size", map_taille), n(PE, "\0size", set_taille),
    n(PS, "slice", slice), n(PS, "indexOf", tx::index_of), n(PS, "charCodeAt", char_code), n(PS, "split", tx::split),
    n(PS, "toUpperCase", tx::maj), n(PS, "toLowerCase", tx::min), n(PS, "toLocaleUpperCase", tx::maj), n(PS, "toLocaleLowerCase", tx::min),
    n(PS, "toString", tx::texte_simple), n(PS, "valueOf", tx::texte_simple), n(PS, "charAt", tx::char_at), n(PS, "at", tx::at), n(PS, "codePointAt", tx::code_point_at),
    n(PS, "substring", tx::substring), n(PS, "substr", tx::substr), n(PS, "trim", tx::trim), n(PS, "trimStart", tx::trim_start), n(PS, "trimEnd", tx::trim_end),
    n(PS, "startsWith", tx::starts_with), n(PS, "endsWith", tx::ends_with), n(PS, "includes", tx::includes), n(PS, "lastIndexOf", tx::last_index_of),
    n(PS, "repeat", tx::repeat), n(PS, "padStart", tx::pad_start), n(PS, "padEnd", tx::pad_end), n(PS, "concat", tx::concat), n(PS, "localeCompare", tx::locale_compare),
    n(PS, "normalize", tx::normalize), n(PS, "replace", tx::replace), n(PS, "replaceAll", tx::replace_all), n(PS, "match", tx::match_),
    n(PS, "search", tx::search), n(Dans("String"), "fromCharCode", tx::from_char_code), n(Dans("String"), "fromCodePoint", tx::from_code_point),
    n(PN, "toString", tx::num_texte), n(PN, "valueOf", tx::num_simple), n(PN, "toFixed", tx::to_fixed), n(PN, "toPrecision", tx::to_precision),
    n(PN, "toExponential", tx::to_exponential), n(PN, "toLocaleString", tx::num_locale),
    n(Proto(rac::P_BOOL), "toString", tx::bool_texte), n(Proto(rac::P_BOOL), "valueOf", tx::bool_simple), n(Proto(rac::P_SYM), "toString", tx::sym_texte),
    n(Proto(rac::P_SYM), "valueOf", tx::sym_simple), n(Proto(rac::P_SYM), "\0description", tx::sym_description), n(Proto(rac::P_ERR), "toString", tx::err_texte),
    n(Dans("Error"), "captureStackTrace", ob::pile_ici),
    n(PR, "exec", tx::exec), n(PR, "test", tx::test), n(PR, "toString", tx::regex_texte), n(PR, "\0source", tx::regex_source), n(PR, "\0flags", tx::regex_flags), n(IN, "regexDrapeaux", tx::regex_drapeaux), n(IN, "regexIntacte", tx::regex_intacte), n(IN, "regexFiger", tx::regex_figer), n(IN, "regexRefaire", tx::regex_refaire), n(IN, "regexDerniere", tx::regex_derniere), n(IN, "regexEntree", tx::regex_entree),
    n(MA, "floor", m_floor), n(MA, "ceil", m_ceil), n(MA, "round", m_round), n(MA, "trunc", m_trunc), n(MA, "abs", m_abs), n(MA, "sqrt", m_sqrt),
    n(MA, "max", m_max), n(MA, "min", m_min), n(MA, "sin", m_sin), n(MA, "cos", m_cos), n(MA, "tan", m_tan), n(MA, "asin", m_asin), n(MA, "acos", m_acos),
    n(MA, "atan", m_atan), n(MA, "sinh", m_sinh), n(MA, "cosh", m_cosh), n(MA, "tanh", m_tanh), n(MA, "asinh", m_asinh), n(MA, "acosh", m_acosh), n(MA, "atanh", m_atanh),
    n(MA, "exp", m_exp), n(MA, "expm1", m_expm1), n(MA, "log", m_log), n(MA, "log2", m_log2), n(MA, "log10", m_log10), n(MA, "log1p", m_log1p), n(MA, "cbrt", m_cbrt),
    n(MA, "sign", m_sign), n(MA, "f16round", m_f16round), n(IN, "sommer", sommer), n(MA, "fround", m_fround), n(MA, "clz32", m_clz32), n(MA, "atan2", m_atan2), n(MA, "pow", m_pow), n(MA, "hypot", m_hypot), n(MA, "imul", m_imul),
    n(MA, "random", m_random),
    n(Global, "BigInt", gr::ctor), n(Dans("BigInt"), "asIntN", gr::as_int_n), n(Dans("BigInt"), "asUintN", gr::as_uint_n),
    n(Proto(rac::P_BIG), "toString", gr::en_texte), n(Proto(rac::P_BIG), "valueOf", gr::valeur),
    n(Dans("JSON"), "parse", tx::json_parse), n(Dans("JSON"), "stringify", tx::json_stringify),
    it(RE, "apply", Genre::ReflectAppel), it(RE, "construct", Genre::Construire), n(RE, "ownKeys", ob::own_keys), n(RE, "has", ob::r_has), n(RE, "get", ob::r_get),
    n(RE, "set", ob::r_set), n(RE, "defineProperty", ob::r_define), n(RE, "deleteProperty", ob::r_delete), n(RE, "getPrototypeOf", ob::get_proto),
    n(RE, "setPrototypeOf", ob::r_set_proto), n(RE, "getOwnPropertyDescriptor", ob::descriptor), n(RE, "isExtensible", ob::r_is_extensible), n(RE, "preventExtensions", ob::r_prevent),
    it(Proto(rac::P_GEN), "next", Genre::Suivant), it(Proto(rac::P_GEN), "throw", Genre::Leve), it(Proto(rac::P_GEN), "return", Genre::Retour),
    n(PP, "then", pr::then), n(Dans("Date"), "now", da::now), n(Dans("Date"), "parse", da::parse), n(Dans("Date"), "UTC", da::utc),
    // Réservées à base.js, ou jamais nommées.
    n(IN, "liee", rien), it(IN, "\0liee", Genre::Liee), it(IN, "\0reprise", Genre::Reprise), n(IN, "mettre", ob::mettre), n(IN, "accesseur", ob::mettre_accesseur),
    n(IN, "iterateur", ob::iterateur), n(IN, "suivant", ob::suivant), n(IN, "ceci", ob::ceci), n(IN, "faible", ob::faible), n(IN, "faibleLire", ob::faible_lire),
    n(IN, "faibleMettre", ob::faible_mettre), n(IN, "promesse", pr::p_neuve), n(IN, "resoudre", pr::p_resoudre), n(IN, "rejeter", pr::p_rejeter),
    n(IN, "de", pr::p_de), n(IN, "sym", ob::sym), n(IN, "date", da::champ), n(IN, "dateMettre", da::mettre), n(IN, "dateTexte", da::texte), n(IN, "revoquer", ob::revoquer),
    n(IN, "racine", ob::racine), n(IN, "connu", connu), n(IN, "partage", partage), n(IN, "royaume", royaume), n(IN, "pendant", pendant), n(IN, "octets", ob::octets), n(IN, "estPromesse", pr::p_est), n(IN, "iterable", ob::iter_js), n(IN, "coller", ob::coller),
    n(IN, "tamponInit", vu::init), n(IN, "tamponInfo", vu::info), n(IN, "tamponTailler", vu::tailler), n(IN, "tamponDetacher", vu::detacher), n(IN, "htmlDda", html_dda),
    n(IN, "tamponCeder", vu::ceder), n(IN, "tamponCopier", vu::copier), n(IN, "vue", vu::neuve), n(IN, "vueInfo", vu::vue_info),
    n(IN, "lireOct", vu::lire_oct), n(IN, "ecrireOct", vu::ecrire_oct),
    n(IN, "estConstructeur", est_constructeur), n(IN, "nommer", nommer), n(IN, "autreRoyaume", autre_royaume), n(IN, "peutAttendre", peut_attendre), n(IN, "dormir", dormir), n(IN, "estRetour", est_retour),
    n(IN, "atomique", pa::atomique), n(IN, "notifier", pa::notifier), n(IN, "\0vide", vide_), n(IN, "normaliser", ob::normaliser_desc), n(IN, "cle", ob::en_cle), n(IN, "puisNu", pr::then_nu), n(IN, "[Symbol.hasInstance]", ob::instance_ordinaire), n(IN, "attendreBloc", pa::attendre), n(IN, "attenteReveillee", pa::reveillee), n(IN, "externaliser", pa::externaliser),
    n(IN, "agentDemarrer", ag::demarrer), n(IN, "agentDiffuser", ag::diffuser), n(IN, "agentRecevoir", ag::recevoir), n(IN, "agentRapporter", ag::rapporter),
    n(IN, "agentRapport", ag::rapport), n(IN, "agentDormir", ag::dormir), n(IN, "agentMaintenant", ag::maintenant),
    n(IN, "pile", pile),
    // Temporal.
    n(IN, "intl", crate::temporal::intl), n(IN, "isoleJs", crate::temporal::isole_js), n(IN, "isole", crate::vm::royaume::isole), n(IN, "isoleCompiler", crate::vm::royaume::compiler), n(IN, "intlTard", crate::temporal::intl_tard), n(IN, "intlFus", crate::temporal::intl_fus), n(IN, "intlIci", crate::temporal::intl_ici), n(IN, "temporal", crate::temporal::charger), n(IN, "fuseau", crate::temporal::fuseau), n(IN, "decalage", crate::temporal::decalage),
    // Modules.
    n(IN, "modImporter", md::importer), n(IN, "modCompiler", md::compiler), n(IN, "modCase", md::case), n(IN, "modCellule", md::cellule), n(IN, "modLiens", md::liens),
    n(IN, "modLire", md::lire), n(IN, "modEcrire", md::ecrire), n(IN, "modPuis", md::puis), n(IN, "modDisque", md::disque), n(IN, "modFichier", md::fichier),
];
fn est_constructeur(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let f = a(m, b, n, 0);
    Ok(bool_v(m.constructeur(f)))
}
/// Le constructeur `Array` d'un autre royaume (`$262.createRealm`, `ShadowRealm`).
fn autre_royaume(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let f = a(m, b, n, 0);
    if !m.multi {
        return Ok(FAUX);
    }
    let r = m.royaume_de(f);
    if r == m.courant {
        return Ok(FAUX);
    }
    let p = m.racines_de(r)[rac::P_TAB];
    let c = m.rac[rac::A_CONSTRUCTOR];
    Ok(bool_v(m.propre(p, c) == Some(f)))
}
/// `N.connu(i, description)` : un symbole bien connu, le même dans tous les royaumes.
fn connu(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (i, d) = (a(m, b, n, 0), a(m, b, n, 1));
    let i = val_ent(i) as usize;
    if m.rac[rac::CONNUS] == 0 {
        m.rac[rac::CONNUS] = m.t.vals(16, TROU);
    }
    let l = m.rac[rac::CONNUS];
    if m.t.l(l, 2 + i) == TROU {
        let s = symbole(m, d, false);
        m.t.ev(l, 2 + i, s);
    }
    Ok(m.t.l(m.rac[rac::CONNUS], 2 + i))
}
/// `N.pendant(newTarget, prototype)` : le prototype correspondant dans le royaume de `newTarget`.
fn pendant(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (nt, p) = (a(m, b, n, 0), a(m, b, n, 1));
    if !m.multi {
        return Ok(p);
    }
    let r = m.royaume_de(nt);
    // Un constructeur : son homonyme de ce royaume.
    if m.t.est(p, k::FON) {
        return Ok(m.pendant_constructeur(p, r));
    }
    Ok(m.pendant_proto(p, r))
}
/// `N.partage(i, valeur)` : un objet commun à tous les royaumes, posé par le premier qui le demande.
fn partage(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (i, v) = (val_ent(a(m, b, n, 0)) as usize, a(m, b, n, 1));
    if m.rac[rac::CONNUS] == 0 {
        m.rac[rac::CONNUS] = m.t.vals(16, TROU);
    }
    let l = m.rac[rac::CONNUS];
    if m.t.l(l, 2 + i) == TROU {
        m.t.ev(l, 2 + i, v);
    }
    Ok(m.t.l(l, 2 + i))
}
/// `$262.IsHTMLDDA` : appelée, elle rend `null`.
fn html_dda(_: &mut Vm, _: u32, _: u32, _: bool) -> Res {
    Ok(NUL)
}
/// `$262.createRealm()` : le `$262` d'un royaume neuf.
fn royaume(m: &mut Vm, _: u32, _: u32, _: bool) -> Res {
    let avant = m.courant;
    let Some(r) = m.creer_royaume() else { return Err(m.erreur("RangeError: too many realms")) };
    m.vers_royaume(r);
    m.global_test262();
    let o = m.lire_global("$262");
    m.vers_royaume(avant);
    Ok(o)
}
/// `N.nommer(fonction, nom)`
fn nommer(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (f, s) = (a(m, b, n, 0), a(m, b, n, 1));
    let c = m.rac[rac::A_NAME];
    if !m.t.est(f, k::FON) {
        return Ok(INDEF);
    }
    m.poser_nom_longueur(f);
    let s = m.t.plat(s);
    m.redefinir(f, c, s, CACHEE | crate::vm::LECTURE);
    Ok(INDEF)
}
/// Pile d'appels d'une vraie erreur, ou `undefined`.
fn pile(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let e = a(m, b, n, 0);
    if !m.t.est_objet(e) || m.t.est(e, k::PROXY) {
        return Ok(INDEF);
    }
    Ok(m.propre(e, m.rac[rac::S_PILE]).unwrap_or(INDEF))
}
fn peut_attendre(m: &mut Vm, _: u32, _: u32, _: bool) -> Res {
    Ok(bool_v(m.peut_attendre))
}
/// `Atomics.wait` sans autre agent pour réveiller : le temps passe, dans la limite de ce que l'hôte accorde.
fn dormir(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let x = a(m, b, n, 0);
    let mut d = std::time::Duration::from_secs_f64(m.num(x)?.min(1e7) / 1e3);
    if let Some(e) = m.echeance {
        d = d.min(e.saturating_duration_since(std::time::Instant::now()));
    }
    std::thread::sleep(d);
    Ok(INDEF)
}
/// La valeur attrapée est-elle le signal du `return()` d'un générateur ?
fn est_retour(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    Ok(bool_v(a(m, b, n, 0) == m.rac[rac::SENT]))
}
fn vide_(_: &mut Vm, _: u32, _: u32, _: bool) -> Res {
    Ok(INDEF)
}
pub fn numero(nom: &str) -> u32 {
    NATIFS.iter().position(|x| x.nom == nom).unwrap() as u32
}

pub fn installer(m: &mut Vm) {
    for x in ["Math", "JSON", "Reflect", "__interne"] {
        let o = m.objet();
        m.global(x, o);
    }
    for (i, x) in NATIFS.iter().enumerate() {
        let f = m.fonction_native(i as u32);
        let nom = m.nom(x.nom.trim_start_matches('\0'));
        m.definir(f, m.rac[rac::A_NAME], nom, CACHEE | crate::vm::LECTURE);
        let o = match x.sur {
            Global => {
                m.global(x.nom, f);
                continue;
            }
            Dans(o) => m.lire_global(o),
            Proto(p) => m.rac[p],
        };
        if x.nom.starts_with('\0') && x.sur != IN {
            ob::def_accesseur(m, o, nom, (f, INDEF), CACHEE);
        } else {
            m.definir(o, nom, f, CACHEE);
        }
    }
    let lier = |m: &mut Vm, f: R, p: R| {
        m.t.ev(f, 6, p);
        m.definir(f, m.rac[rac::A_PROTOTYPE], p, CACHEE | crate::vm::LECTURE | crate::vm::FIXE);
        m.definir(p, m.rac[rac::A_CONSTRUCTOR], f, CACHEE);
    };
    for (c, p) in [("Object", rac::P_OBJ), ("Array", rac::P_TAB), ("Map", rac::P_MAP), ("String", rac::P_TXT), ("Number", rac::P_NUM), ("Error", rac::P_ERR), ("Symbol", rac::P_SYM), ("Function", rac::P_FON), ("Boolean", rac::P_BOOL), ("Set", rac::P_SET), ("RegExp", rac::P_REGEX), ("Date", rac::P_DATE), ("BigInt", rac::P_BIG)] {
        let (f, p) = (m.lire_global(c), m.rac[p]);
        lier(m, f, p);
    }
    let vide = m.rac[rac::T_VIDE];
    m.definir(m.rac[rac::P_TXT], m.rac[rac::A_LENGTH], ent(0), CACHEE | crate::vm::LECTURE | crate::vm::FIXE);
    m.definir(m.rac[rac::P_TAB], m.rac[rac::A_LENGTH], ent(0), CACHEE | crate::vm::FIXE);
    let pf = m.rac[rac::P_FON];
    m.definir(pf, m.rac[rac::A_LENGTH], ent(0), CACHEE | crate::vm::LECTURE);
    m.definir(pf, m.rac[rac::A_NAME], vide, CACHEE | crate::vm::LECTURE);
    let e = m.nom("Error");
    m.definir(m.rac[rac::P_ERR], m.rac[rac::A_NAME], e, CACHEE);
    m.definir(m.rac[rac::P_ERR], m.rac[rac::A_MESSAGE], vide, CACHEE);
    for (i, s) in ERREURS.iter().enumerate() {
        let f = m.fonction_liee(numero("Error"), ent(i as i32));
        let (n, p) = (m.nom(s), m.rac[rac::P_ERRS + i]);
        m.definir(f, m.rac[rac::A_NAME], n, CACHEE | crate::vm::LECTURE);
        lier(m, f, p);
        m.definir(p, m.rac[rac::A_NAME], n, CACHEE);
        m.definir(p, m.rac[rac::A_MESSAGE], vide, CACHEE);
        let e = m.lire_global("Error");
        m.changer_proto(f, e);
        m.global(s, f);
    }
    // Ni réécrites, ni retirées : des propriétés de l'objet global, et non des variables.
    let g = m.rac[rac::GLOBJ];
    for (nom, x) in [("Infinity", f64::INFINITY), ("NaN", f64::NAN), ("undefined", f64::NAN)] {
        let v = if nom == "undefined" { INDEF } else { m.t.reel(x) };
        let c = m.nom(nom);
        m.redefinir(g, c, v, CACHEE | crate::vm::LECTURE | crate::vm::FIXE);
    }
    m.global("globalThis", g);
    let sy = m.lire_global("Symbol");
    for (i, n) in [(rac::S_ITER, "iterator"), (rac::S_ASYNC, "asyncIterator"), (rac::S_PRIM, "toPrimitive"), (rac::S_TAG, "toStringTag"), (rac::S_INST, "hasInstance")] {
        if m.rac[i] == 0 {
            let d = m.nom(&format!("Symbol.{n}"));
            m.rac[i] = symbole(m, d, false);
        }
        let s = m.rac[i];
        let n = m.nom(n);
        m.definir(sy, n, s, CACHEE | crate::vm::LECTURE | crate::vm::FIXE);
    }
    for i in [rac::S_INTERNE, rac::S_CHAMPS, rac::S_PILE] {
        if m.rac[i] == 0 {
            m.rac[i] = symbole(m, INDEF, true);
        }
    }
    // `Number.prototype` est lui-même le nombre 0 ; de même pour les booléens et les textes.
    for (p, v) in [(rac::P_NUM, ent(0)), (rac::P_BOOL, FAUX), (rac::P_TXT, vide)] {
        m.definir(m.rac[p], m.rac[rac::S_INTERNE], v, CACHEE);
    }
    m.rac[rac::GENERIQUES] = m.objet();
    let f = m.fonction_native(numero("[Symbol.hasInstance]"));
    let nom = m.nom("[Symbol.hasInstance]");
    m.definir(f, m.rac[rac::A_NAME], nom, CACHEE | crate::vm::LECTURE);
    m.definir(f, m.rac[rac::A_LENGTH], ent(1), CACHEE | crate::vm::LECTURE);
    m.definir(pf, m.rac[rac::S_INST], f, CACHEE | crate::vm::LECTURE | crate::vm::FIXE);
    m.rac[rac::INSTANCE_ORDINAIRE] = f;
    let p = m.rac[rac::P_PROMESSE];
    let t = m.nom("then");
    m.rac[rac::THEN] = m.propre(p, t).unwrap();
    m.rac[rac::REPRISE] = m.fonction_native(numero("\0reprise"));
    let src = include_str!("base.js");
    let p = crate::compile::compiler(src, m, 0).unwrap_or_else(|e| panic!("base.js : {e}"));
    m.sources = m.sources.max(src.len() as u32);
    let f = m.installer(&p);
    if m.appeler(f, INDEF, &[]).is_err() {
        let e = m.rac[rac::LEVE];
        panic!("base.js : {}", m.decrire(e));
    }
    m.global("__interne", TROU);
    m.rac[rac::N_BASE] = ent(m.noms.len() as i32);
}
