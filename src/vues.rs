//! `ArrayBuffer`, tableaux typés et `DataView` : des octets d'un seul tenant et des vues dessus.
//! Ce qui relève de la norme (vérifications, `species`, méthodes) est écrit dans `base.js`.
//!
//! Tampon : un objet dont la propriété interne est un VALS
//! `[marque, octets, longueur, maximum | -1, drapeaux, l'objet]`, les octets étant un BRUT.
//! Vue : une cellule `VUE` `[forme, débordement, VALS du tampon, décalage, longueur | AUTO, genre]`.
use crate::grand as gr;
use crate::natif::a;
use crate::tas::*;
use crate::vm::{rac, Res, Vm, CACHEE};
use num_bigint::{BigInt, Sign};

/// Première case du VALS d'un tampon.
const MARQUE_TAMPON: V = ent(0x0b0f);
const OCTETS: usize = 1;
const LONGUEUR: usize = 2;
const MAXIMUM: usize = 3;
const DRAPEAUX: usize = 4;
const OBJET: usize = 5;
pub const DETACHE: i32 = 1;
pub const PARTAGE: i32 = 2;
pub const IMMUABLE: i32 = 4;
/// Les octets sont dans un bloc hors du tas (`partage`), désigné par son rang.
pub const EXTERNE: i32 = 8;
/// Une vue dont la longueur suit celle de son tampon.
pub const AUTO: u32 = u32::MAX;
/// Au-delà, `RangeError` plutôt que d'épuiser le tas.
const TAILLE_MAX: f64 = (1u32 << 28) as f64;

pub const GENRES: [u32; 12] = [1, 1, 1, 2, 2, 4, 4, 2, 4, 8, 8, 8];
pub const DATAVIEW: u32 = 12;

fn champ(m: &Vm, t: R, i: usize) -> V {
    m.t.l(t, 2 + i)
}
fn poser(m: &mut Vm, t: R, i: usize, v: V) {
    m.t.ev(t, 2 + i, v)
}
/// VALS du tampon porté par `o`.
pub fn tampon_de(m: &mut Vm, o: V) -> Option<R> {
    if !m.t.est(o, k::OBJ) {
        return None;
    }
    m.propre(o, m.rac[rac::S_INTERNE]).filter(|&t| m.t.est(t, k::VALS) && m.t.l(t, 1) == 6 && m.t.l(t, 2) == MARQUE_TAMPON)
}
fn tampon(m: &mut Vm, o: V) -> Result<R, ()> {
    tampon_de(m, o).ok_or_else(|| m.erreur("TypeError: Receiver is not an ArrayBuffer"))
}
pub fn drapeaux(m: &Vm, t: R) -> i32 {
    val_ent(champ(m, t, DRAPEAUX))
}
pub fn maximum(m: &Vm, t: R) -> i32 {
    val_ent(champ(m, t, MAXIMUM))
}
/// Rang du bloc partagé qui porte les octets, s'ils sont sortis du tas.
pub fn externe(m: &Vm, t: R) -> Option<usize> {
    (drapeaux(m, t) & EXTERNE != 0).then(|| val_ent(champ(m, t, OCTETS)) as usize)
}
pub fn externaliser(m: &mut Vm, t: R, bloc: usize, longueur: usize, max: i32) {
    let dr = drapeaux(m, t) | EXTERNE | PARTAGE;
    for (i, v) in [(OCTETS, bloc as i32), (LONGUEUR, longueur as i32), (MAXIMUM, max), (DRAPEAUX, dr)] {
        poser(m, t, i, ent(v));
    }
}
/// Début et longueur des octets.
fn zone(m: &Vm, t: R) -> (*mut u8, usize) {
    if let (Some(i), Some(f)) = (externe(m, t), &m.fils) {
        // Un autre fil peut avoir agrandi le bloc.
        return (f.blocs[i].debut(), f.blocs[i].longueur());
    }
    let n = val_ent(champ(m, t, LONGUEUR)) as usize;
    if n == 0 {
        return (std::ptr::NonNull::dangling().as_ptr(), 0);
    }
    // SAFETY : un BRUT, dont les octets suivent l'en-tête.
    (unsafe { m.t.p(champ(m, t, OCTETS)).add(2).cast() }, n)
}
pub fn octets(m: &Vm, t: R) -> &[u8] {
    let (p, n) = zone(m, t);
    // SAFETY : `n` octets à partir de `p`.
    unsafe { std::slice::from_raw_parts(p, n) }
}
#[allow(clippy::mut_from_ref)]
fn octets_mut(m: &Vm, t: R) -> &mut [u8] {
    let (p, n) = zone(m, t);
    // SAFETY : comme `octets` ; aucune autre référence à ces octets ne vit pendant l'appel.
    unsafe { std::slice::from_raw_parts_mut(p, n) }
}
/// Cellule de `n` octets à zéro, où `debut` est recopié.
fn neufs(m: &mut Vm, n: usize, debut: Option<(R, usize)>) -> R {
    let r = m.t.neuf(k::BRUT, 2 + n.div_ceil(4));
    m.t.e(r, 1, n as u32);
    // SAFETY : `n` octets viennent d'être réservés.
    let o = unsafe { std::slice::from_raw_parts_mut(m.t.p(r).add(2).cast::<u8>(), n.div_ceil(4) * 4) };
    o.fill(0);
    if let Some((t, l)) = debut {
        o[..l].copy_from_slice(&octets(m, t)[..l]);
    }
    r
}
fn taille(m: &mut Vm, v: V) -> Result<usize, ()> {
    let x = m.num(v)?;
    if x > TAILLE_MAX {
        return Err(m.erreur("RangeError: Array buffer allocation failed"));
    }
    Ok(x.max(0.0) as usize)
}

/// `N.tamponInit(objet, longueur, maximum | -1, drapeaux)`
pub fn init(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (o, l, max, dr) = (a(m, b, n, 0), a(m, b, n, 1), a(m, b, n, 2), a(m, b, n, 3));
    let l = taille(m, l)?;
    let max = m.num(max)?;
    if max > TAILLE_MAX {
        return Err(m.erreur("RangeError: Array buffer allocation failed"));
    }
    let br = neufs(m, l, None);
    let t = m.t.vals(6, MARQUE_TAMPON);
    for (i, v) in [br, ent(l as i32), ent(max as i32), dr, o].into_iter().enumerate() {
        poser(m, t, i + 1, v);
    }
    m.definir(o, m.rac[rac::S_INTERNE], t, CACHEE);
    Ok(o)
}
/// `N.tamponInfo(objet, quoi)` : longueur, maximum, drapeaux ; `undefined` si ce n'est pas un tampon.
pub fn info(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (o, q) = (a(m, b, n, 0), a(m, b, n, 1));
    let Some(t) = tampon_de(m, o) else { return Ok(INDEF) };
    Ok(match val_ent(q) {
        0 => ent(zone(m, t).1 as i32),
        1 => champ(m, t, MAXIMUM),
        _ => champ(m, t, DRAPEAUX),
    })
}
fn retailler(m: &mut Vm, t: R, n: usize) {
    if let (Some(i), Some(f)) = (externe(m, t), &m.fils) {
        return f.blocs[i].agrandir(n);
    }
    let ancienne = val_ent(champ(m, t, LONGUEUR)) as usize;
    let cap = m.t.l(champ(m, t, OCTETS), 1) as usize;
    if n > cap {
        // La capacité double, sans dépasser le maximum annoncé.
        let max = val_ent(champ(m, t, MAXIMUM)).max(0) as usize;
        let r = neufs(m, n.max((cap * 2).min(max)), Some((t, ancienne)));
        poser(m, t, OCTETS, r);
    }
    poser(m, t, LONGUEUR, ent(n as i32));
    // Ce qui sort est effacé : un agrandissement ne doit montrer que des zéros.
    if n < ancienne {
        let br = champ(m, t, OCTETS);
        // SAFETY : la capacité du BRUT couvre l'ancienne longueur.
        unsafe { std::ptr::write_bytes(m.t.p(br).add(2).cast::<u8>().add(n), 0, ancienne - n) };
    }
}
/// `N.tamponTailler(objet, longueur)`
pub fn tailler(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (o, l) = (a(m, b, n, 0), a(m, b, n, 1));
    let l = taille(m, l)?;
    let t = tampon(m, o)?;
    retailler(m, t, l);
    Ok(INDEF)
}
fn detacher_(m: &mut Vm, t: R) {
    let br = neufs(m, 0, None);
    poser(m, t, OCTETS, br);
    poser(m, t, LONGUEUR, ent(0));
    let dr = val_ent(champ(m, t, DRAPEAUX));
    poser(m, t, DRAPEAUX, ent(dr | DETACHE));
}
pub fn detacher(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let o = a(m, b, n, 0);
    let t = tampon(m, o)?;
    detacher_(m, t);
    Ok(INDEF)
}
/// `N.tamponCeder(source, destination, longueur, maximum, drapeaux)` : les octets changent de tampon.
pub fn ceder(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (s, d, l, max, dr) = (a(m, b, n, 0), a(m, b, n, 1), a(m, b, n, 2), a(m, b, n, 3), a(m, b, n, 4));
    let l = taille(m, l)?;
    let s = tampon(m, s)?;
    let max = m.num(max)?;
    let br = champ(m, s, OCTETS);
    let ancienne = val_ent(champ(m, s, LONGUEUR)) as usize;
    let t = m.t.vals(6, MARQUE_TAMPON);
    for (i, v) in [br, ent(ancienne as i32), ent(max as i32), dr, d].into_iter().enumerate() {
        poser(m, t, i + 1, v);
    }
    retailler(m, t, l);
    detacher_(m, s);
    m.definir(d, m.rac[rac::S_INTERNE], t, CACHEE);
    Ok(d)
}
/// `N.tamponCopier(dest, i, source, j, n)`, les deux plages pouvant se recouvrir.
pub fn copier(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (d, i, s, j, l) = (a(m, b, n, 0), a(m, b, n, 1), a(m, b, n, 2), a(m, b, n, 3), a(m, b, n, 4));
    let (i, j, l) = (m.num(i)? as usize, m.num(j)? as usize, m.num(l)? as usize);
    let (d, s) = (tampon(m, d)?, tampon(m, s)?);
    let l = l.min(octets(m, s).len().saturating_sub(j)).min(octets(m, d).len().saturating_sub(i));
    if l > 0 {
        let (de, vers) = (octets(m, s)[j..].as_ptr(), octets_mut(m, d)[i..].as_mut_ptr());
        // SAFETY : plages bornées ci-dessus.
        unsafe { std::ptr::copy(de, vers, l) };
    }
    Ok(INDEF)
}

// ---- vues ----
/// `N.vue(prototype, tampon, décalage, longueur | undefined, genre)`
pub fn neuve(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (p, t, d, l, g) = (a(m, b, n, 0), a(m, b, n, 1), a(m, b, n, 2), a(m, b, n, 3), a(m, b, n, 4));
    let d = m.num(d)? as u32;
    let l = if l == INDEF { AUTO } else { m.num(l)? as u32 };
    let t = tampon(m, t)?;
    let f = m.forme_racine(p, 0);
    let r = m.t.neuf(k::VUE, 7);
    for (i, v) in [f, 0, t, d, l, val_ent(g) as u32].into_iter().enumerate() {
        m.t.e(r, 1 + i, v);
    }
    Ok(r)
}
/// Longueur en éléments (en octets pour un `DataView`) ; `None` : détaché ou hors des limites.
pub fn longueur(m: &Vm, o: R) -> Option<u32> {
    let (t, d, l, g) = (m.t.l(o, 3), m.t.l(o, 4), m.t.l(o, 5), m.t.l(o, 6));
    if val_ent(champ(m, t, DRAPEAUX)) & DETACHE != 0 {
        return None;
    }
    let total = zone(m, t).1 as u32;
    let e = if g == DATAVIEW { 1 } else { GENRES[g as usize] };
    if d > total {
        return None;
    }
    if l == AUTO {
        Some((total - d) / e)
    } else {
        (d as u64 + l as u64 * e as u64 <= total as u64).then_some(l)
    }
}
/// `N.vueInfo(vue, quoi)` : genre, tampon, décalage, longueur demandée, longueur effective (-1 : hors limites).
pub fn vue_info(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (o, q) = (a(m, b, n, 0), a(m, b, n, 1));
    if !m.t.est(o, k::VUE) {
        return Ok(INDEF);
    }
    let x = match val_ent(q) {
        0 => m.t.l(o, 6) as i64,
        1 => return Ok(champ(m, m.t.l(o, 3), OBJET)),
        2 => m.t.l(o, 4) as i64,
        3 => {
            let l = m.t.l(o, 5);
            if l == AUTO { -1 } else { l as i64 }
        }
        _ => longueur(m, o).map_or(-1, |x| x as i64),
    };
    Ok(ent(x as i32))
}

/// Demi-précision, arrondi au plus proche pair.
pub fn en_f16(x: f64) -> u16 {
    let b = x.to_bits();
    let signe = ((b >> 48) & 0x8000) as u16;
    let e = ((b >> 52) & 0x7ff) as i32 - 1023;
    let f = b & 0xf_ffff_ffff_ffff;
    if e == 1024 {
        return signe | if f != 0 { 0x7e00 } else { 0x7c00 };
    }
    if e > 15 {
        return signe | 0x7c00;
    }
    if e < -25 {
        return signe;
    }
    // Mantisse entière avec son bit implicite, ramenée à 10 bits (moins pour les dénormalisés).
    let m = f | 1 << 52;
    let dec = if e < -14 { 42 + (-14 - e) as u32 } else { 42 };
    let (q, reste, moitie) = (m >> dec, m & ((1 << dec) - 1), 1u64 << (dec - 1));
    let q = q + (reste > moitie || (reste == moitie && q & 1 != 0)) as u64;
    if e < -14 {
        return signe | q as u16;
    }
    // Le bit implicite (0x400) s'ajoute à l'exposant : une retenue passe à l'exposant suivant.
    signe | (((e + 14) as u64) << 10).wrapping_add(q) as u16
}
pub fn de_f16(x: u16) -> f64 {
    let s = if x & 0x8000 != 0 { -1.0 } else { 1.0 };
    let (e, f) = ((x >> 10) & 31, (x & 1023) as f64);
    s * match e {
        0 => f * 2f64.powi(-24),
        31 => {
            if f == 0.0 {
                f64::INFINITY
            } else {
                f64::NAN
            }
        }
        _ => (1024.0 + f) * 2f64.powi(e as i32 - 25),
    }
}
/// Valeur lue à l'octet `i` (petit-boutiste, ou renversé), dans les limites.
fn decoder(m: &mut Vm, t: R, i: usize, genre: u32, petit: bool) -> V {
    let n = GENRES[genre as usize] as usize;
    let mut o = [0u8; 8];
    o[..n].copy_from_slice(&octets(m, t)[i..i + n]);
    if !petit {
        o[..n].reverse();
    }
    valeur(m, u64::from_le_bytes(o), genre)
}
/// Valeur JavaScript des bits d'un élément.
pub fn valeur(m: &mut Vm, x: u64, genre: u32) -> V {
    match genre {
        0 => ent(x as u8 as i8 as i32),
        1 | 2 => ent(x as u8 as i32),
        3 => ent(x as u16 as i16 as i32),
        4 => ent(x as u16 as i32),
        5 => m.t.nombre(x as u32 as i32 as f64),
        6 => m.t.nombre(x as u32 as f64),
        7 => m.t.nombre(de_f16(x as u16)),
        8 => m.t.nombre(f32::from_bits(x as u32) as f64),
        9 => m.t.nombre(f64::from_bits(x)),
        10 => gr::neuf(m, &BigInt::from(x as i64)).unwrap_or(INDEF),
        _ => gr::neuf(m, &BigInt::from(x)).unwrap_or(INDEF),
    }
}
/// Octets (petit-boutistes) d'une valeur : la conversion, qui peut appeler du JavaScript, précède
/// toute vérification de limites.
pub fn convertir(m: &mut Vm, v: V, genre: u32) -> Result<u64, ()> {
    if genre >= 10 {
        let x = gr::en_big(m, v)?;
        let bas = x.magnitude().iter_u64_digits().next().unwrap_or(0);
        return Ok(if x.sign() == Sign::Minus { bas.wrapping_neg() } else { bas });
    }
    let x = match m.reel_de(v) {
        Some(x) => x,
        None => m.num(v)?,
    };
    Ok(match genre {
        2 => {
            let x = if x.is_nan() { 0.0 } else { x.clamp(0.0, 255.0) };
            x.round_ties_even() as u64
        }
        7 => en_f16(x) as u64,
        8 => (x as f32).to_bits() as u64,
        9 => x.to_bits(),
        _ => Vm::i32_de(x) as u32 as u64,
    })
}
fn encoder(m: &mut Vm, t: R, i: usize, genre: u32, x: u64, petit: bool) {
    let n = GENRES[genre as usize] as usize;
    let mut o = x.to_le_bytes();
    if !petit {
        o[..n].reverse();
    }
    octets_mut(m, t)[i..i + n].copy_from_slice(&o[..n]);
}
/// `N.lireOct(tampon, octet, genre, petit)` ; `undefined` hors limites.
pub fn lire_oct(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (o, i, g, le) = (a(m, b, n, 0), a(m, b, n, 1), a(m, b, n, 2), a(m, b, n, 3));
    let i = m.num(i)? as usize;
    let t = tampon(m, o)?;
    let g = val_ent(g) as u32;
    if i + GENRES[g as usize] as usize > octets(m, t).len() {
        return Ok(INDEF);
    }
    let le = m.vrai(le);
    Ok(decoder(m, t, i, g, le))
}
/// `N.ecrireOct(tampon, octet, genre, petit, valeur)`
pub fn ecrire_oct(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (o, i, g, le, v) = (a(m, b, n, 0), a(m, b, n, 1), a(m, b, n, 2), a(m, b, n, 3), a(m, b, n, 4));
    let i = m.num(i)? as usize;
    let g = val_ent(g) as u32;
    let x = convertir(m, v, g)?;
    let t = tampon(m, o)?;
    if i + GENRES[g as usize] as usize <= octets(m, t).len() {
        let le = m.vrai(le);
        encoder(m, t, i, g, x, le);
    }
    Ok(INDEF)
}

/// Clé qui est un nombre en écriture canonique (`CanonicalNumericIndexString`).
pub fn numerique(m: &mut Vm, cle: R) -> Option<f64> {
    if m.t.sorte(cle) != k::T8 {
        return None;
    }
    let b = m.t.oct(cle);
    if !matches!(b.first(), Some(b'0'..=b'9' | b'-' | b'I' | b'N')) {
        return None;
    }
    if let Some(i) = m.indice(cle) {
        return Some(i as f64);
    }
    let s = m.rust(cle);
    if s == "-0" {
        return Some(-0.0);
    }
    let x: f64 = match s.as_str() {
        "Infinity" => f64::INFINITY,
        "-Infinity" => f64::NEG_INFINITY,
        "NaN" => f64::NAN,
        _ => s.parse().ok().filter(|x: &f64| x.is_finite())?,
    };
    (crate::vm::ecrire_nombre(x) == s).then_some(x)
}
/// Rang valide dans la vue (`IsValidIntegerIndex`).
pub fn rang(m: &Vm, o: R, x: f64) -> Option<u32> {
    let l = longueur(m, o)?;
    (x.trunc() == x && !(x == 0.0 && x.is_sign_negative()) && x >= 0.0 && x < l as f64).then_some(x as u32)
}
/// Élément `i`, supposé valide.
pub fn element(m: &mut Vm, o: R, i: u32) -> V {
    let (t, d, g) = (m.t.l(o, 3), m.t.l(o, 4), m.t.l(o, 6));
    decoder(m, t, (d + i * GENRES[g as usize]) as usize, g, true)
}
pub fn lire_el(m: &mut Vm, o: R, x: f64) -> V {
    match rang(m, o, x) {
        Some(i) => element(m, o, i),
        None => INDEF,
    }
}
/// Convertit puis écrit, si le rang est (encore) valide.
pub fn ecrire_el(m: &mut Vm, o: R, x: f64, v: V) -> Result<(), ()> {
    let g = m.t.l(o, 6);
    let y = convertir(m, v, g)?;
    let t = m.t.l(o, 3);
    if val_ent(champ(m, t, DRAPEAUX)) & IMMUABLE != 0 {
        return Ok(());
    }
    if let Some(i) = rang(m, o, x) {
        let d = m.t.l(o, 4);
        encoder(m, t, (d + i * GENRES[g as usize]) as usize, g, y, true);
    }
    Ok(())
}
pub fn immuable(m: &Vm, o: R) -> bool {
    val_ent(champ(m, m.t.l(o, 3), DRAPEAUX)) & IMMUABLE != 0
}
/// Une vue dont la longueur peut changer sans elle : elle ne peut pas être rendue inextensible.
pub fn variable(m: &Vm, o: R) -> bool {
    let t = m.t.l(o, 3);
    val_ent(champ(m, t, MAXIMUM)) >= 0 && (val_ent(champ(m, t, DRAPEAUX)) & PARTAGE == 0 || m.t.l(o, 5) == AUTO)
}
