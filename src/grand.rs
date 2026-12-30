//! `BigInt` : cellule brute `[nombre de mots, signe, mots de 32 bits…]`, les calculs par `num-bigint`.
//! Seuls les chemins lents passent ici : l'interpréteur rapide ne connaît que les entiers et les flottants.
use crate::code::Op;
use crate::tas::*;
use crate::vm::{rac, Res, Vm};
use num_bigint::{BigInt, Sign};
use std::cmp::Ordering;

/// Au-delà, `RangeError` : un seul nombre ne doit pas remplir la mémoire.
const BITS_MAX: u64 = 1 << 20;

pub fn lire(t: &Tas, r: R) -> BigInt {
    let n = t.l(r, 1) as usize;
    let l = (0..n).map(|i| t.l(r, 3 + i)).collect();
    let s = match (n, t.l(r, 2)) {
        (0, _) => Sign::NoSign,
        (_, 0) => Sign::Plus,
        _ => Sign::Minus,
    };
    BigInt::new(s, l)
}
pub fn neuf(m: &mut Vm, x: &BigInt) -> Res {
    if x.bits() > BITS_MAX {
        return Err(trop_grand(m));
    }
    let l: Vec<u32> = x.magnitude().to_u32_digits();
    let r = m.t.neuf(k::BIG, 3 + l.len());
    m.t.e(r, 1, l.len() as u32);
    m.t.e(r, 2, (x.sign() == Sign::Minus) as u32);
    l.iter().enumerate().for_each(|(i, &v)| m.t.e(r, 3 + i, v));
    Ok(r)
}
fn trop_grand(m: &mut Vm) {
    m.erreur("RangeError: Maximum BigInt size exceeded")
}
pub fn empreinte(t: &Tas, r: R) -> u32 {
    (0..t.l(r, 1) as usize).fold(t.l(r, 2), |h, i| (h ^ t.l(r, 3 + i)).wrapping_mul(0x9e37_79b1))
}
pub fn memes(t: &Tas, a: R, b: R) -> bool {
    let n = t.l(a, 1) as usize;
    n == t.l(b, 1) as usize && (2..3 + n).all(|i| t.l(a, i) == t.l(b, i))
}

/// `StringToBigInt`.
pub fn analyser(s: &str) -> Option<BigInt> {
    let s = s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    if s.is_empty() {
        return Some(BigInt::default());
    }
    if let Some((h, b)) = [("0x", 16), ("0X", 16), ("0b", 2), ("0B", 2), ("0o", 8), ("0O", 8)].iter().find_map(|x| s.strip_prefix(x.0).map(|h| (h, x.1))) {
        return chiffres(h, b);
    }
    let (moins, h) = match s.as_bytes()[0] {
        b'-' => (true, &s[1..]),
        b'+' => (false, &s[1..]),
        _ => (false, s),
    };
    chiffres(h, 10).map(|x| if moins { -x } else { x })
}
fn chiffres(h: &str, base: u32) -> Option<BigInt> {
    if h.is_empty() || h.len() as u64 > BITS_MAX / 3 || !h.bytes().all(|c| (c as char).is_digit(base)) {
        return None;
    }
    BigInt::parse_bytes(h.as_bytes(), base)
}
/// Entier exact d'un flottant entier.
fn de_reel(x: f64) -> Option<BigInt> {
    if !x.is_finite() || x.fract() != 0.0 {
        return None;
    }
    if x.abs() < 9e18 {
        return Some(BigInt::from(x as i64));
    }
    let b = x.to_bits();
    let (e, frac) = (((b >> 52) & 0x7ff) as i64 - 1075, (b & ((1 << 52) - 1)) | 1 << 52);
    let v = BigInt::from(frac) << e as usize;
    Some(if x < 0.0 { -v } else { v })
}
pub fn en_reel(x: &BigInt) -> f64 {
    // Arrondi exact au plus proche : celui de la lecture d'un nombre.
    x.to_string().parse().unwrap_or(f64::NAN)
}

/// `ToBigInt` : un nombre est refusé.
pub fn en_big(m: &mut Vm, v: V) -> Result<BigInt, ()> {
    let p = m.primitif(v, 1)?;
    if m.t.est(p, k::BIG) {
        return Ok(lire(&m.t, p));
    }
    if matches!(p, VRAI | FAUX) {
        return Ok(BigInt::from((p == VRAI) as u32));
    }
    if m.t.est_texte(p) {
        let s = m.rust(p);
        return analyser(&s).ok_or_else(|| m.erreur(&format!("SyntaxError: Cannot convert {s} to a BigInt")));
    }
    Err(m.erreur("TypeError: Cannot convert value to a BigInt"))
}

/// Résultat de `ToNumeric`.
pub enum Num {
    F(f64),
    B(BigInt),
}
pub fn numerique(m: &mut Vm, v: V) -> Result<Num, ()> {
    if let Some(x) = m.reel_de(v) {
        return Ok(Num::F(x));
    }
    let p = m.primitif(v, 1)?;
    Ok(if m.t.est(p, k::BIG) { Num::B(lire(&m.t, p)) } else { Num::F(m.num(p)?) })
}
fn melange(m: &mut Vm) {
    m.erreur("TypeError: Cannot mix BigInt and other types, use explicit conversions")
}

/// Opération binaire dont au moins un opérande n'est pas un simple nombre.
#[inline(never)]
pub fn operer(m: &mut Vm, op: Op, x: V, y: V) -> Res {
    let a = numerique(m, x)?;
    let b = numerique(m, y)?;
    match (a, b) {
        (Num::F(a), Num::F(b)) => {
            let z = match op {
                Op::Add => a + b,
                Op::Sous => a - b,
                Op::Mult => a * b,
                Op::Div => a / b,
                Op::Mod => a % b,
                Op::Puis => {
                    if b.is_nan() || (a.abs() == 1.0 && b.is_infinite()) { f64::NAN } else { a.powf(b) }
                }
                _ => {
                    let (a, b) = (Vm::i32_de(a), Vm::i32_de(b));
                    match op {
                        Op::Et => (a & b) as f64,
                        Op::Ou => (a | b) as f64,
                        Op::Oux => (a ^ b) as f64,
                        Op::Gauche => a.wrapping_shl(b as u32 & 31) as f64,
                        Op::Droite => (a >> (b & 31)) as f64,
                        _ => (a as u32 >> (b & 31)) as f64,
                    }
                }
            };
            Ok(m.t.nombre(z))
        }
        (Num::B(a), Num::B(b)) => calculer(m, op, a, b),
        _ => Err(melange(m)),
    }
}
fn calculer(m: &mut Vm, op: Op, a: BigInt, b: BigInt) -> Res {
    let nul = b.sign() == Sign::NoSign;
    let z = match op {
        Op::Add => a + b,
        Op::Sous => a - b,
        Op::Mult => {
            if a.bits() + b.bits() > BITS_MAX + 1 {
                return Err(trop_grand(m));
            }
            a * b
        }
        Op::Div | Op::Mod if nul => return Err(m.erreur("RangeError: Division by zero")),
        Op::Div => a / b,
        Op::Mod => a % b,
        Op::Puis => {
            if b.sign() == Sign::Minus {
                return Err(m.erreur("RangeError: Exponent must be non-negative"));
            }
            let petit = a.bits() <= 1;
            match u32::try_from(&b) {
                _ if petit => {
                    // 0, 1, -1 : quel que soit l'exposant.
                    if nul { BigInt::from(1) } else if a.sign() == Sign::Minus && !b.bit(0) { -a } else { a }
                }
                Ok(e) if (a.bits() - 1).saturating_mul(e as u64) <= BITS_MAX => a.pow(e),
                _ => return Err(trop_grand(m)),
            }
        }
        Op::Et => a & b,
        Op::Ou => a | b,
        Op::Oux => a ^ b,
        Op::Gauche | Op::Droite => {
            // `x >> n` est `x << -n`.
            let n = if op == Op::Droite { -b } else { b };
            let d = u64::try_from(n.magnitude()).unwrap_or(u64::MAX);
            if n.sign() == Sign::Minus {
                if d >= a.bits() + 1 { BigInt::from(if a.sign() == Sign::Minus { -1 } else { 0 }) } else { a >> d as usize }
            } else if a.sign() == Sign::NoSign {
                a
            } else if d.saturating_add(a.bits()) > BITS_MAX {
                return Err(trop_grand(m));
            } else {
                a << d as usize
            }
        }
        _ => return Err(m.erreur("TypeError: BigInts have no unsigned right shift, use >> instead")),
    };
    neuf(m, &z)
}
/// `-x`, `~x`, et le pas de `++`/`--` (`d` = ±1).
#[inline(never)]
pub fn unaire(m: &mut Vm, op: Op, x: V, d: i32) -> Res {
    Ok(match numerique(m, x)? {
        Num::F(a) => {
            let z = match op {
                Op::Neg => -a,
                Op::NonBits => !Vm::i32_de(a) as f64,
                _ => a + d as f64,
            };
            m.t.nombre(z)
        }
        Num::B(a) => {
            let z = match op {
                Op::Neg => -a,
                Op::NonBits => !a,
                _ => a + BigInt::from(d),
            };
            neuf(m, &z)?
        }
    })
}

/// Ordre mathématique d'un BigInt et d'un nombre ; `None` pour `NaN`.
fn avec_reel(a: &BigInt, x: f64) -> Option<Ordering> {
    if x.is_nan() {
        return None;
    }
    if x.is_infinite() {
        return Some(if x > 0.0 { Ordering::Less } else { Ordering::Greater });
    }
    let e = de_reel(x.floor())?;
    Some(a.cmp(&e).then(if x.fract() == 0.0 { Ordering::Equal } else { Ordering::Less }))
}
/// Comparaison de deux primitives dont l'une est un BigInt.
pub fn comparer(m: &mut Vm, a: V, b: V) -> Result<Option<Ordering>, ()> {
    let (ga, gb) = (m.t.est(a, k::BIG), m.t.est(b, k::BIG));
    if ga && gb {
        return Ok(Some(lire(&m.t, a).cmp(&lire(&m.t, b))));
    }
    let (g, x, inverse) = if ga { (a, b, false) } else { (b, a, true) };
    let g = lire(&m.t, g);
    let o = if m.t.est_texte(x) {
        let s = m.rust(x);
        analyser(&s).map(|y| g.cmp(&y))
    } else {
        let y = m.num(x)?;
        avec_reel(&g, y)
    };
    Ok(if inverse { o.map(Ordering::reverse) } else { o })
}
/// `==` entre primitives de sortes différentes dont l'une est un BigInt.
pub fn egal(m: &mut Vm, a: V, b: V) -> Result<bool, ()> {
    if matches!(a, INDEF | NUL) || matches!(b, INDEF | NUL) || m.t.est(a, k::SYM) || m.t.est(b, k::SYM) {
        return Ok(false);
    }
    Ok(comparer(m, a, b)? == Some(Ordering::Equal))
}

fn ce(m: &mut Vm, b: u32) -> Result<BigInt, ()> {
    let mut v = m.pl(b);
    if m.t.est(v, k::OBJ) {
        if let Some(x) = m.propre(v, m.rac[rac::S_INTERNE]) {
            v = x;
        }
    }
    if m.t.est(v, k::BIG) {
        Ok(lire(&m.t, v))
    } else {
        Err(m.erreur("TypeError: BigInt.prototype method requires that 'this' be a BigInt"))
    }
}
fn arg(m: &Vm, b: u32, n: u32, i: u32) -> V {
    crate::natif::a(m, b, n, i)
}
/// `BigInt(v)`.
pub fn ctor(m: &mut Vm, b: u32, n: u32, neuf_: bool) -> Res {
    if neuf_ {
        return Err(m.erreur("TypeError: BigInt is not a constructor"));
    }
    let p = m.primitif(arg(m, b, n, 0), 1)?;
    if let Some(x) = m.reel_de(p) {
        let Some(z) = de_reel(x) else { return Err(m.erreur("RangeError: The number cannot be converted to a BigInt because it is not an integer")) };
        return neuf(m, &z);
    }
    if m.t.est(p, k::BIG) {
        return Ok(p);
    }
    let z = en_big(m, p)?;
    neuf(m, &z)
}
fn borne(m: &mut Vm, b: u32, n: u32, signe: bool) -> Res {
    let bits = arg(m, b, n, 0);
    let bits = if bits == INDEF { 0.0 } else { m.num(bits)? };
    let bits = if bits.is_nan() { 0.0 } else { bits.trunc() };
    if !(0.0..=9007199254740991.0).contains(&bits) {
        return Err(m.erreur("RangeError: Invalid value: not (convertible to) a safe integer"));
    }
    let bits = bits as u64;
    let x = en_big(m, arg(m, b, n, 1))?;
    // Déjà dans l'intervalle : inutile de former 2^bits.
    let dedans = if signe { x.bits() < bits } else { x.sign() != Sign::Minus && x.bits() <= bits };
    if dedans {
        return neuf(m, &x);
    }
    if bits == 0 {
        return neuf(m, &BigInt::default());
    }
    if bits > BITS_MAX {
        return Err(trop_grand(m));
    }
    let tout = BigInt::from(1) << bits as usize;
    let mut z: BigInt = &x % &tout;
    if z.sign() == Sign::Minus {
        z += &tout;
    }
    if signe && z.bit(bits - 1) {
        z -= &tout;
    }
    neuf(m, &z)
}
pub fn as_int_n(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    borne(m, b, n, true)
}
pub fn as_uint_n(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    borne(m, b, n, false)
}
pub fn en_texte(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let x = ce(m, b)?;
    let base = arg(m, b, n, 0);
    let base = if base == INDEF { 10.0 } else { m.num(base)?.trunc() };
    if !(2.0..=36.0).contains(&base) {
        return Err(m.erreur("RangeError: toString() radix must be between 2 and 36"));
    }
    let s = x.to_str_radix(base as u32);
    Ok(m.t.texte(&s))
}
pub fn valeur(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    let x = ce(m, b)?;
    neuf(m, &x)
}
pub fn texte(m: &mut Vm, r: R) -> Res {
    let s = lire(&m.t, r).to_string();
    Ok(m.t.texte(&s))
}
