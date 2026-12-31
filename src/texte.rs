//! Textes, nombres, expressions régulières, JSON.
use crate::natif::{a, borne, ce_texte, ceci_simple, sous_texte, vals_de};
use crate::objets;
use crate::tas::*;
use crate::vm::{rac, Res, Vm, CACHEE, CASE, SPECIALE};
use std::rc::Rc;

type Rs<T> = Result<T, ()>;

pub fn unites(m: &mut Vm, s: R) -> Vec<u16> {
    let s = m.t.plat(s);
    if m.t.sorte(s) == k::T8 { m.t.oct(s).iter().map(|&c| c as u16).collect() } else { m.t.uni(s).to_vec() }
}
fn arg_texte(m: &mut Vm, b: u32, n: u32, i: u32) -> Rs<R> {
    let v = a(m, b, n, i);
    let v = m.txt(v)?;
    Ok(m.t.plat(v))
}
fn arg_num(m: &mut Vm, b: u32, n: u32, i: u32) -> Rs<f64> {
    let v = a(m, b, n, i);
    if v == INDEF {
        return Ok(0.0);
    }
    let x = m.num(v)?;
    Ok(if x.is_nan() { 0.0 } else { x.trunc() })
}
/// Position de `y` dans `x` à partir de `d`.
fn trouver<T: PartialEq + Copy>(x: &[T], y: &[T], d: usize) -> Option<usize> {
    let Some(&t) = y.first() else { return Some(d.min(x.len())) };
    if x.len() < y.len() {
        return None;
    }
    let mut i = d;
    while i <= x.len() - y.len() {
        i += x[i..=x.len() - y.len()].iter().position(|&c| c == t)?;
        if x[i..].starts_with(y) {
            return Some(i);
        }
        i += 1;
    }
    None
}
fn position(m: &mut Vm, s: R, y: R, d: usize) -> Option<usize> {
    if m.t.sorte(s) == k::T8 {
        if m.t.sorte(y) != k::T8 {
            return None;
        }
        return trouver(m.t.oct(s), m.t.oct(y), d);
    }
    let y = unites(m, y);
    trouver(m.t.uni(s), &y, d)
}
pub fn index_of(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (s, y, d) = (ce_texte(m, b)?, arg_texte(m, b, n, 0)?, arg_num(m, b, n, 1)?);
    let d = d.clamp(0.0, m.t.l(s, 1) as f64) as usize;
    Ok(ent(position(m, s, y, d).map_or(-1, |i| i as i32)))
}
pub fn last_index_of(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (s, y) = (ce_texte(m, b)?, arg_texte(m, b, n, 0)?);
    let (x, y) = (unites(m, s), unites(m, y));
    let d = a(m, b, n, 1);
    let d = if d == INDEF { f64::INFINITY } else { m.num(d)? };
    let d = if d.is_nan() { usize::MAX } else { d.max(0.0) as usize };
    if y.len() > x.len() {
        return Ok(ent(-1));
    }
    Ok(ent((0..=(x.len() - y.len()).min(d)).rev().find(|&i| x[i..].starts_with(&y)).map_or(-1, |i| i as i32)))
}
fn sans_regex(m: &mut Vm, b: u32, v: V) -> Rs<()> {
    // `this` est converti avant que l'argument soit examiné (`IsRegExp` peut lever).
    ce_texte(m, b)?;
    if m.t.est_objet(v) && est_regex(m, v)? { Err(m.erreur("TypeError: First argument must not be a regular expression")) } else { Ok(()) }
}
pub fn includes(m: &mut Vm, b: u32, n: u32, c: bool) -> Res {
    let v = a(m, b, n, 0);
    sans_regex(m, b, v)?;
    Ok(bool_v(index_of(m, b, n, c)? != ent(-1)))
}
pub fn starts_with(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let v = a(m, b, n, 0);
    sans_regex(m, b, v)?;
    let (s, y, d) = (ce_texte(m, b)?, arg_texte(m, b, n, 0)?, arg_num(m, b, n, 1)?);
    let (d, l, ly) = (d.clamp(0.0, m.t.l(s, 1) as f64) as u32, m.t.l(s, 1), m.t.l(y, 1));
    if d + ly > l {
        return Ok(FAUX);
    }
    if m.t.sorte(s) == k::T8 && m.t.sorte(y) == k::T8 {
        return Ok(bool_v(m.t.oct(s)[d as usize..].starts_with(m.t.oct(y))));
    }
    let y = unites(m, y);
    Ok(bool_v(unites(m, s)[d as usize..].starts_with(&y)))
}
pub fn ends_with(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let v = a(m, b, n, 0);
    sans_regex(m, b, v)?;
    let (s, y) = (ce_texte(m, b)?, arg_texte(m, b, n, 0)?);
    let (l, f) = (m.t.l(s, 1), a(m, b, n, 1));
    let f = borne(m, f, l, l)?;
    let y = unites(m, y);
    Ok(bool_v(unites(m, s)[..f as usize].ends_with(&y)))
}
pub fn char_at(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (s, i) = (ce_texte(m, b)?, arg_num(m, b, n, 0)?);
    Ok(if i >= 0.0 && i < m.t.l(s, 1) as f64 { m.caractere(s, i as u32) } else { m.rac[rac::T_VIDE] })
}
pub fn at(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (s, i) = (ce_texte(m, b)?, arg_num(m, b, n, 0)?);
    let l = m.t.l(s, 1) as f64;
    let i = if i < 0.0 { i + l } else { i };
    Ok(if i >= 0.0 && i < l { m.caractere(s, i as u32) } else { INDEF })
}
pub fn code_point_at(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (s, i) = (ce_texte(m, b)?, arg_num(m, b, n, 0)?);
    if !(i >= 0.0 && i < m.t.l(s, 1) as f64) {
        return Ok(INDEF);
    }
    let i = i as usize;
    if m.t.sorte(s) == k::T8 {
        return Ok(ent(m.t.oct(s)[i] as i32));
    }
    let u = m.t.uni(s);
    let c = u[i] as i32;
    Ok(ent(match u.get(i + 1) {
        Some(&d) if (0xd800..0xdc00).contains(&c) && (0xdc00..0xe000).contains(&d) => 0x10000 + ((c - 0xd800) << 10) + (d as i32 - 0xdc00),
        _ => c,
    }))
}
pub fn substring(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (s, d) = (ce_texte(m, b)?, arg_num(m, b, n, 0)?);
    let l = m.t.l(s, 1) as f64;
    let f = if a(m, b, n, 1) == INDEF { l } else { arg_num(m, b, n, 1)? };
    let (d, f) = (d.clamp(0.0, l) as u32, f.clamp(0.0, l) as u32);
    Ok(sous_texte(m, s, d.min(f), d.max(f)))
}
pub fn substr(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (s, d) = (ce_texte(m, b)?, a(m, b, n, 0));
    let l = m.t.l(s, 1);
    let d = borne(m, d, l, 0)?;
    let c = if a(m, b, n, 1) == INDEF { l as f64 } else { arg_num(m, b, n, 1)? };
    Ok(sous_texte(m, s, d, d + c.clamp(0.0, (l - d) as f64) as u32))
}
fn blanc(c: u16) -> bool {
    matches!(c, 9..=13 | 32 | 0xa0 | 0x1680 | 0x2000..=0x200a | 0x2028 | 0x2029 | 0x202f | 0x205f | 0x3000 | 0xfeff)
}
fn rogner(m: &mut Vm, b: u32, g: bool, d: bool) -> Res {
    let s = ce_texte(m, b)?;
    let u = unites(m, s);
    let i = if g { u.iter().position(|&c| !blanc(c)).unwrap_or(u.len()) } else { 0 };
    let j = if d { u.iter().rposition(|&c| !blanc(c)).map_or(i, |j| j + 1) } else { u.len() };
    Ok(if (i, j) == (0, u.len()) { s } else { sous_texte(m, s, i as u32, j.max(i) as u32) })
}
pub fn trim(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    rogner(m, b, true, true)
}
pub fn trim_start(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    rogner(m, b, true, false)
}
pub fn trim_end(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    rogner(m, b, false, true)
}
pub fn repeat(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (s, x) = (ce_texte(m, b)?, arg_num(m, b, n, 0)?);
    if x < 0.0 || x == f64::INFINITY {
        return Err(m.erreur("RangeError: Invalid count value"));
    }
    if x * m.t.l(s, 1) as f64 > crate::vm::TEXTE_MAX as f64 {
        return Err(m.erreur("RangeError: Invalid string length"));
    }
    if m.t.sorte(s) == k::T8 {
        let r = m.t.oct(s).repeat(x as usize);
        return Ok(m.t.texte8(&r));
    }
    let r = m.t.uni(s).repeat(x as usize);
    Ok(m.t.texte16(&r))
}
fn completer(m: &mut Vm, b: u32, n: u32, avant: bool) -> Res {
    let (s, x) = (ce_texte(m, b)?, arg_num(m, b, n, 0)?);
    let l = m.t.l(s, 1) as f64;
    let c = if a(m, b, n, 1) == INDEF { vec![32] } else { let c = arg_texte(m, b, n, 1)?; unites(m, c) };
    if x <= l || c.is_empty() {
        return Ok(s);
    }
    if x > crate::vm::TEXTE_MAX as f64 {
        return Err(m.erreur("RangeError: Invalid string length"));
    }
    let r: Vec<u16> = c.iter().copied().cycle().take((x - l) as usize).collect();
    let r = m.t.texte16(&r);
    Ok(if avant { m.t.concat(r, s) } else { m.t.concat(s, r) })
}
pub fn pad_start(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    completer(m, b, n, true)
}
pub fn pad_end(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    completer(m, b, n, false)
}
pub fn concat(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let mut s = ce_texte(m, b)?;
    for i in 0..n {
        let y = arg_texte(m, b, n, i)?;
        s = m.coller(s, y)?;
    }
    Ok(s)
}
fn casse(m: &mut Vm, b: u32, haut: bool) -> Res {
    let s = ce_texte(m, b)?;
    if m.t.sorte(s) == k::T8 && m.t.oct(s).is_ascii() {
        let o = m.t.oct(s);
        if !o.iter().any(|c| if haut { c.is_ascii_lowercase() } else { c.is_ascii_uppercase() }) {
            return Ok(s);
        }
        let o = if haut { o.to_ascii_uppercase() } else { o.to_ascii_lowercase() };
        return Ok(m.t.texte8(&o));
    }
    let r = m.rust(s);
    Ok(m.t.texte(&if haut { r.to_uppercase() } else { r.to_lowercase() }))
}
pub fn maj(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    casse(m, b, true)
}
pub fn min(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    casse(m, b, false)
}
/// Ordre des dictionnaires : lettres sans accent ni casse, puis accents, puis minuscules d'abord.
pub fn locale_compare(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    use unicode_normalization::UnicodeNormalization;
    let (x, y) = (ce_texte(m, b)?, arg_texte(m, b, n, 0)?);
    let (x, y) = (m.rust(x), m.rust(y));
    let rang = |c: char| if c.is_whitespace() { 0 } else if c.is_alphabetic() { 3 } else if c.is_numeric() { 2 } else { 1 };
    let base = |s: &str| s.nfd().filter(|c| !unicode_normalization::char::is_combining_mark(*c)).flat_map(char::to_lowercase).map(|c| (rang(c), c)).collect::<Vec<_>>();
    let accents = |s: &str| s.nfd().flat_map(char::to_lowercase).collect::<Vec<_>>();
    let o = base(&x).cmp(&base(&y)).then_with(|| accents(&x).cmp(&accents(&y))).then_with(|| y.cmp(&x));
    Ok(ent(o as i32))
}
pub fn normalize(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    use unicode_normalization::UnicodeNormalization;
    let s = ce_texte(m, b)?;
    let f = a(m, b, n, 0);
    let f = if f == INDEF { None } else { Some(m.txt(f)?) };
    let (s, f) = (m.rust(s), f.map_or_else(|| "NFC".into(), |f| m.rust(f)));
    let r: String = match f.as_str() {
        "NFC" => s.nfc().collect(),
        "NFD" => s.nfd().collect(),
        "NFKC" => s.nfkc().collect(),
        "NFKD" => s.nfkd().collect(),
        _ => return Err(m.erreur("RangeError: The normalization form should be one of NFC, NFD, NFKC, NFKD.")),
    };
    Ok(m.t.texte(&r))
}
pub fn from_char_code(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let mut u = vec![];
    for i in 0..n {
        u.push(Vm::i32_de(m.num(m.pl(b + 1 + i))?) as u16);
    }
    Ok(m.t.texte16(&u))
}
pub fn from_code_point(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let mut u = vec![];
    for i in 0..n {
        let x = m.num(m.pl(b + 1 + i))?;
        if !(0.0..=1114111.0).contains(&x) || x.fract() != 0.0 {
            return Err(m.erreur("RangeError: Invalid code point"));
        }
        let c = x as u32;
        if c < 0x10000 { u.push(c as u16) } else { u.extend([0xd800 + ((c - 0x10000) >> 10) as u16, 0xdc00 + (c & 0x3ff) as u16]) }
    }
    Ok(m.t.texte16(&u))
}

// ---- valeurs simples ----
pub fn en_texte(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    let o = m.pl(b);
    let f = m.lire(o, m.rac[rac::A_TOSTRING])?;
    m.appeler(f, o, &[])
}
macro_rules! simple {
    ($nom:ident $dit:expr, $test:expr) => {
        fn $nom(m: &mut Vm, b: u32) -> Res {
            let v = ceci_simple(m, b);
            let ok: fn(&Vm, V) -> bool = $test;
            if ok(m, v) { Ok(v) } else { Err(m.erreur($dit)) }
        }
    };
}
simple!(ce_nombre "TypeError: Number.prototype method requires that 'this' be a Number", |m, v| est_ent(v) || m.t.est(v, k::NUM));
simple!(ce_booleen "TypeError: Boolean.prototype method requires that 'this' be a Boolean", |_, v| matches!(v, VRAI | FAUX));
simple!(ce_symbole "TypeError: Symbol.prototype method requires that 'this' be a Symbol", |m, v| m.t.est(v, k::SYM));
simple!(ce_texte_strict "TypeError: String.prototype method requires that 'this' be a String", |m, v| m.t.est_texte(v));
pub fn texte_simple(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    ce_texte_strict(m, b)
}
pub fn num_simple(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    ce_nombre(m, b)
}
pub fn bool_simple(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    ce_booleen(m, b)
}
pub fn bool_texte(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    let v = ce_booleen(m, b)?;
    m.txt(v)
}
pub fn sym_simple(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    ce_symbole(m, b)
}
pub fn sym_description(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    let v = ce_symbole(m, b)?;
    Ok(m.t.l(v, 2))
}
pub fn sym_texte(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    let v = ce_symbole(m, b)?;
    let d = m.t.l(v, 2);
    let d = if d == INDEF { String::new() } else { m.rust(d) };
    Ok(m.t.texte(&format!("Symbol({d})")))
}
pub fn err_texte(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    let o = m.pl(b);
    if !m.t.est_objet(o) {
        return Err(m.erreur("TypeError: Error.prototype.toString requires that 'this' be an Object"));
    }
    let mut l = [String::new(), String::new()];
    for (i, c) in [rac::A_NAME, rac::A_MESSAGE].into_iter().enumerate() {
        let v = m.lire(o, m.rac[c])?;
        if v != INDEF {
            let v = m.txt(v)?;
            l[i] = m.rust(v);
        } else if i == 0 {
            l[0] = "Error".into();
        }
    }
    let [n, s] = l;
    Ok(m.t.texte(&if s.is_empty() { n } else if n.is_empty() { s } else { format!("{n}: {s}") }))
}

// ---- nombres ----
pub fn num_texte(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let v = ce_nombre(m, b)?;
    let r = a(m, b, n, 0);
    let r = if r == INDEF { 10.0 } else { m.num(r)? };
    if !(2.0..=36.0).contains(&r) {
        return Err(m.erreur("RangeError: toString() radix must be between 2 and 36"));
    }
    let (x, r) = (m.num(v)?, r as u32);
    if r == 10 || !x.is_finite() {
        return m.txt(v);
    }
    let (mut e, mut f) = (x.abs().trunc(), x.abs().fract());
    let chiffre = |d: u32| char::from_digit(d, r).unwrap();
    let mut s = vec![];
    while e >= 1.0 {
        s.push(chiffre((e % r as f64) as u32));
        e = (e / r as f64).trunc();
    }
    if s.is_empty() {
        s.push('0');
    }
    if x < 0.0 {
        s.push('-');
    }
    s.reverse();
    if f > 0.0 {
        s.push('.');
        // Le plus court développement qui désigne encore ce nombre.
        let mut delta = (0.5 * (f64::from_bits(x.abs().to_bits() + 1) - x.abs())).max(f64::MIN_POSITIVE);
        loop {
            f *= r as f64;
            delta *= r as f64;
            let d = f as u32;
            f -= d as f64;
            s.push(chiffre(d));
            if f > 0.5 || (f == 0.5 && d & 1 == 1) {
                if f + delta > 1.0 {
                    // Retenue.
                    while let Some(c) = s.pop() {
                        if c == '.' {
                            break;
                        }
                        let d = c.to_digit(r).unwrap() + 1;
                        if d < r {
                            s.push(chiffre(d));
                            break;
                        }
                    }
                    break;
                }
            }
            if f < delta {
                break;
            }
        }
    }
    Ok(m.t.texte(&s.into_iter().collect::<String>()))
}
/// `x` avec `d` décimales, les demis arrondis vers le haut.
fn fixe(x: f64, d: usize) -> String {
    let s = format!("{x:.d$}");
    let y = x.abs() * 10f64.powi(d as i32);
    if y.fract() == 0.5 {
        let l = format!("{:.*}", d + 60, x.abs());
        let p = l.find('.').unwrap() + d + 1;
        if l[p..].starts_with('5') && l[p + 1..].bytes().all(|c| c == b'0') {
            return format!("{:.*}", d, x + x.signum() * 10f64.powi(-(d as i32)) * 0.1);
        }
    }
    s
}
pub fn to_fixed(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let v = ce_nombre(m, b)?;
    let (x, d) = (m.num(v)?, arg_num(m, b, n, 0)?);
    if !(0.0..=100.0).contains(&d) {
        return Err(m.erreur("RangeError: toFixed() digits argument must be between 0 and 100"));
    }
    if !x.is_finite() || x.abs() >= 1e21 {
        return m.txt(v);
    }
    let s = fixe(x, d as usize);
    Ok(m.t.texte(if x == 0.0 { s.trim_start_matches('-') } else { &s }))
}
/// `d` décimales en notation à exposant ; à égale distance, vers la plus grande (et non vers le pair).
fn exposant(x: f64, d: usize) -> String {
    // Développement exact : un réel n'a jamais plus de 767 chiffres significatifs.
    let exact = format!("{:.800e}", x.abs());
    let (mantisse, e) = exact.split_once('e').unwrap();
    let mut chiffres: Vec<u8> = mantisse.bytes().filter(u8::is_ascii_digit).collect();
    let mut e: i32 = e.parse().unwrap();
    let monte = chiffres[d + 1] >= b'5';
    chiffres.truncate(d + 1);
    if monte {
        let mut i = chiffres.len();
        loop {
            if i == 0 {
                chiffres.insert(0, b'1');
                chiffres.pop();
                e += 1;
                break;
            }
            i -= 1;
            if chiffres[i] != b'9' {
                chiffres[i] += 1;
                break;
            }
            chiffres[i] = b'0';
        }
    }
    let mut r = String::from(if x < 0.0 { "-" } else { "" });
    r.push(chiffres[0] as char);
    if d > 0 {
        r.push('.');
        r.extend(chiffres[1..].iter().map(|&c| c as char));
    }
    format!("{r}e{e}")
}
pub fn to_exponential(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let v = ce_nombre(m, b)?;
    let (x, d) = (m.num(v)?, arg_num(m, b, n, 0)?);
    if !x.is_finite() {
        return m.txt(v);
    }
    if a(m, b, n, 0) != INDEF && !(0.0..=100.0).contains(&d) {
        return Err(m.erreur("RangeError: toExponential() argument must be between 0 and 100"));
    }
    // `-0` s'écrit comme `0`.
    let x = x + 0.0;
    let s = if a(m, b, n, 0) == INDEF { format!("{x:e}") } else { exposant(x, d as usize) };
    Ok(m.t.texte(&if s.contains("e-") { s } else { s.replace('e', "e+") }))
}
pub fn to_precision(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let v = ce_nombre(m, b)?;
    let (x, p) = (m.num(v)?, arg_num(m, b, n, 0)?);
    if a(m, b, n, 0) == INDEF || !x.is_finite() {
        return m.txt(v);
    }
    if !(1.0..=100.0).contains(&p) {
        return Err(m.erreur("RangeError: toPrecision() argument must be between 1 and 100"));
    }
    let p = p as i32;
    let x = x + 0.0;
    let s = exposant(x, p as usize - 1);
    let e: i32 = s.split('e').nth(1).unwrap().parse().unwrap();
    let r = if e < -6 || e >= p { if e < 0 { s } else { s.replace('e', "e+") } } else { fixe(x, (p - 1 - e) as usize) };
    Ok(m.t.texte(&r))
}
/// Séparateurs de milliers, trois décimales au plus : la présentation anglaise.
pub fn num_locale(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let v = ce_nombre(m, b)?;
    let x = m.num(v)?;
    if !x.is_finite() {
        let s = if x.is_nan() { "NaN" } else if x > 0.0 { "∞" } else { "-∞" };
        return Ok(m.t.texte(s));
    }
    let o = a(m, b, n, 1);
    let (mut mi, mut ma) = (0.0, 3.0);
    if m.t.est_objet(o) {
        let (p, q) = (m.lire_nom(o, "minimumFractionDigits")?, m.lire_nom(o, "maximumFractionDigits")?);
        if p != INDEF {
            mi = m.num(p)?.clamp(0.0, 100.0);
            ma = mi.max(3.0);
        }
        if q != INDEF {
            ma = m.num(q)?.clamp(0.0, 100.0);
        }
    }
    let s = fixe(x, ma as usize);
    let (e, f) = s.split_once('.').unwrap_or((&s, ""));
    let mut f = f.to_string();
    while f.len() > mi as usize && f.ends_with('0') {
        f.pop();
    }
    let (sg, e) = e.strip_prefix('-').map_or(("", e), |e| ("-", e));
    let mut r = String::from(sg);
    for (i, c) in e.chars().enumerate() {
        if i > 0 && (e.len() - i) % 3 == 0 {
            r.push(',');
        }
        r.push(c);
    }
    if !f.is_empty() {
        r.push('.');
        r += &f;
    }
    Ok(m.t.texte(&r))
}
pub fn parse_int(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let v = a(m, b, n, 0);
    if est_ent(v) && n < 2 {
        return Ok(v);
    }
    let s = m.txt(v)?;
    let s = m.rust(s);
    let mut s = s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    let mut neg = false;
    if let Some(r) = s.strip_prefix(['-', '+']) {
        neg = s.starts_with('-');
        s = r;
    }
    let r = a(m, b, n, 1);
    let mut r = Vm::i32_de(m.num(r)?);
    if (r == 0 || r == 16) && (s.starts_with("0x") || s.starts_with("0X")) {
        s = &s[2..];
        r = 16;
    }
    let r = if r == 0 { 10 } else { r };
    if !(2..=36).contains(&r) {
        return Ok(m.t.reel(f64::NAN));
    }
    let f = s.find(|c: char| !c.is_digit(r as u32)).unwrap_or(s.len());
    if f == 0 {
        return Ok(m.t.reel(f64::NAN));
    }
    let x = if r == 10 { s[..f].parse().unwrap() } else { s[..f].chars().fold(0.0, |x, c| x * r as f64 + c.to_digit(r as u32).unwrap() as f64) };
    Ok(m.t.nombre(if neg { -x } else { x }))
}
pub fn parse_float(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let v = a(m, b, n, 0);
    if est_ent(v) {
        return Ok(v);
    }
    let s = m.txt(v)?;
    let s = m.rust(s);
    let s = s.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    let o = s.as_bytes();
    let mut i = (o.first().is_some_and(|c| b"+-".contains(c))) as usize;
    if s[i..].starts_with("Infinity") {
        return Ok(m.t.reel(if o[0] == b'-' { f64::NEG_INFINITY } else { f64::INFINITY }));
    }
    let chiffres = |mut i: usize| {
        while o.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1
        }
        i
    };
    let d = i;
    i = chiffres(i);
    let mut vus = i - d;
    if o.get(i) == Some(&b'.') {
        let j = chiffres(i + 1);
        vus += j - i - 1;
        i = j;
    }
    if vus == 0 {
        return Ok(m.t.reel(f64::NAN));
    }
    if o.get(i).is_some_and(|c| b"eE".contains(c)) {
        let j = i + 1 + o.get(i + 1).is_some_and(|c| b"+-".contains(c)) as usize;
        let f = chiffres(j);
        if f > j {
            i = f;
        }
    }
    let x: f64 = s[..i].parse().unwrap_or(f64::NAN);
    Ok(m.t.nombre(x))
}
pub fn is_nan(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let v = a(m, b, n, 0);
    Ok(bool_v(m.num(v)?.is_nan()))
}
pub fn is_finite(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let v = a(m, b, n, 0);
    Ok(bool_v(m.num(v)?.is_finite()))
}

// ---- adresses ----
fn encoder(m: &mut Vm, b: u32, n: u32, gardes: &str) -> Res {
    let s = arg_texte(m, b, n, 0)?;
    let u = unites(m, s);
    let Ok(s) = String::from_utf16(&u) else { return Err(m.erreur("URIError: URI malformed")) };
    let mut r = String::new();
    for c in s.bytes() {
        if c.is_ascii_alphanumeric() || gardes.as_bytes().contains(&c) { r.push(c as char) } else { r += &format!("%{c:02X}") }
    }
    Ok(m.t.texte(&r))
}
pub fn enc_comp(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    encoder(m, b, n, "-_.!~*'()")
}
pub fn enc_uri(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    encoder(m, b, n, "-_.!~*'();/?:@&=+$,#")
}
fn decoder(m: &mut Vm, b: u32, n: u32, gardes: &str) -> Res {
    let s = arg_texte(m, b, n, 0)?;
    let s = m.rust(s);
    let o = s.as_bytes();
    let mut r = vec![];
    let mut i = 0;
    while i < o.len() {
        if o[i] != b'%' {
            r.push(o[i]);
            i += 1;
            continue;
        }
        let Some(c) = s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok()) else { return Err(m.erreur("URIError: URI malformed")) };
        if gardes.as_bytes().contains(&c) { r.extend(&o[i..i + 3]) } else { r.push(c) }
        i += 3;
    }
    match String::from_utf8(r) {
        Ok(r) => Ok(m.t.texte(&r)),
        Err(_) => Err(m.erreur("URIError: URI malformed")),
    }
}
pub fn dec_comp(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    decoder(m, b, n, "")
}
pub fn dec_uri(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    decoder(m, b, n, ";/?:@&=+$,#")
}
pub fn escape(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let s = arg_texte(m, b, n, 0)?;
    let mut r = String::new();
    for c in unites(m, s) {
        if c < 128 && ((c as u8).is_ascii_alphanumeric() || b"@*_+-./".contains(&(c as u8))) { r.push(c as u8 as char) } else if c < 256 { r += &format!("%{c:02X}") } else { r += &format!("%u{c:04X}") }
    }
    Ok(m.t.texte(&r))
}
pub fn unescape(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let s = arg_texte(m, b, n, 0)?;
    let u = unites(m, s);
    let hexa = |l: Option<&[u16]>| l.and_then(|l| String::from_utf16(l).ok()).filter(|s| s.bytes().all(|c| c.is_ascii_hexdigit())).and_then(|s| u16::from_str_radix(&s, 16).ok());
    let (mut r, mut i) = (vec![], 0);
    while i < u.len() {
        if u[i] == b'%' as u16 {
            if u.get(i + 1) == Some(&(b'u' as u16)) {
                if let Some(c) = hexa(u.get(i + 2..i + 6)) {
                    r.push(c);
                    i += 6;
                    continue;
                }
            } else if let Some(c) = hexa(u.get(i + 1..i + 3)) {
                r.push(c);
                i += 3;
                continue;
            }
        }
        r.push(u[i]);
        i += 1;
    }
    Ok(m.t.texte16(&r))
}

// ---- code ----
pub fn eval(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let direct = std::mem::take(&mut m.eval_direct);
    let v = a(m, b, n, 0);
    if !m.t.est_texte(v) {
        return Ok(v);
    }
    let mut s = m.rust(v);
    if !direct {
        return m.evaluer(&s);
    }
    // Un eval direct hérite du mode strict de son appelant.
    if m.appelant_strict() {
        s.insert_str(0, "\"use strict\";");
    }
    let ceci = m.pl(b);
    let (e, ctx) = m.portee_eval();
    m.evaluer_dans(&s, ceci, e, ctx)
}
pub fn fonction(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let mut l = vec![];
    for i in 0..n {
        let s = arg_texte(m, b, n, i)?;
        l.push(m.rust(s));
    }
    let corps = l.pop().unwrap_or_default();
    m.evaluer(&format!("(function anonymous({}\n) {{\n{corps}\n}})", l.join(",")))
}

// ---- expressions régulières ----
// État interne : VALS [source, drapeaux, numéro, jeton].
const LAST: &str = "lastIndex";
pub fn regex_neuve(m: &mut Vm, src: V, dr: V) -> Res {
    let c = vals_de(m, &[src, dr, ent(0), ent(-1)]);
    let f = m.forme_racine(m.rac[rac::P_REGEX], 2);
    let o = m.objet_de(f);
    m.definir(o, m.rac[rac::S_INTERNE], c, CACHEE);
    let l = m.nom(LAST);
    m.definir(o, l, ent(0), CACHEE | crate::vm::FIXE);
    Ok(o)
}
fn regex_de(m: &mut Vm, o: V) -> Option<R> {
    if !m.t.est(o, k::OBJ) {
        return None;
    }
    m.propre(o, m.rac[rac::S_INTERNE]).filter(|&c| m.t.est(c, k::VALS) && m.t.l(c, 1) == 4 && m.t.est_texte(m.t.l(c, 2)))
}
pub fn regex_ctor(m: &mut Vm, b: u32, n: u32, neuf: bool) -> Res {
    let (mut s, mut d) = (a(m, b, n, 0), a(m, b, n, 1));
    let comme = est_regex(m, s)?;
    if comme && !neuf && d == INDEF {
        let c = m.nom_fixe("constructor");
        let c = m.lire(s, c)?;
        let ici = m.nom_fixe("RegExp");
        if c == m.lire(m.rac[rac::GLOBJ], ici)? {
            return Ok(s);
        }
    }
    if let Some(c) = regex_de(m, s) {
        let d = if d == INDEF { m.t.l(c, 3) } else { m.txt(d)? };
        let d = m.t.plat(d);
        let o = regex_neuve(m, m.t.l(c, 2), d)?;
        let c = regex_de(m, o).unwrap();
        compilee(m, c)?;
        return Ok(o);
    }
    if comme {
        let c = m.nom_fixe("source");
        let x = m.lire(s, c)?;
        if d == INDEF {
            let c = m.nom_fixe("flags");
            d = m.lire(s, c)?;
        }
        s = x;
    }
    let vide = m.rac[rac::T_VIDE];
    let (s, d) = (if s == INDEF { vide } else { m.txt(s)? }, if d == INDEF { vide } else { m.txt(d)? });
    let s = m.t.plat(s);
    let d = m.t.plat(d);
    let o = regex_neuve(m, s, d)?;
    let c = regex_de(m, o).unwrap();
    compilee(m, c)?;
    Ok(o)
}
/// Le motif sans `\A`, `\z` ni `\Z` ; `None` s'il n'en a pas (hors des classes).
fn bornes(s: &str) -> Option<String> {
    let mut r = String::with_capacity(s.len());
    let (mut classe, mut vu) = (0, false);
    let mut l = s.chars();
    while let Some(c) = l.next() {
        match c {
            '\\' => {
                let x = l.next();
                let par = match x {
                    Some('A') if classe == 0 => Some(r"(?<![\s\S])"),
                    Some('z') if classe == 0 => Some(r"(?![\s\S])"),
                    Some('Z') if classe == 0 => Some(r"(?=(?:\r\n|[\n\r\u2028\u2029])?(?![\s\S]))"),
                    _ => None,
                };
                match par {
                    Some(p) => {
                        r.push_str(p);
                        vu = true;
                    }
                    None => {
                        r.push('\\');
                        r.extend(x);
                    }
                }
                continue;
            }
            '[' => classe += 1,
            ']' if classe > 0 => classe -= 1,
            _ => {}
        }
        r.push(c);
    }
    vu.then_some(r)
}
fn compilee(m: &mut Vm, c: R) -> Rs<Rc<regress::Regex>> {
    let j = ent(m.jeton as i32 & 0x3fff_ffff);
    if m.t.l(c, 5) == j {
        return Ok(m.regexes[val_ent(m.t.l(c, 4)) as usize].clone());
    }
    let cle = (unites(m, m.t.l(c, 2)), m.rust(m.t.l(c, 3)));
    let i = match m.regex.get(&cle) {
        Some(&i) => i,
        None => {
            let (u, d) = &cle;
            let s = &String::from_utf16_lossy(u);
            if d.chars().any(|x| !"dgimsuvy".contains(x) || d.matches(x).count() > 1) {
                let e = format!("SyntaxError: Invalid flags supplied to RegExp constructor '{d}'");
                return Err(m.erreur(&e));
            }
            // `\A`, `\z` et `\Z` (début et fin du texte entier), réécrits en assertions que les deux
            // analyseurs connaissent.
            let reecrit = d.contains(['u', 'v']).then(|| bornes(s)).flatten();
            let (s0, s, u) = match &reecrit {
                Some(r) => (s.as_str(), r.as_str(), r.encode_utf16().collect()),
                None => (s.as_str(), s.as_str(), u.clone()),
            };
            // La grammaire de la norme est plus stricte que ce que `regress` accepte.
            let al = oxc_allocator::Allocator::default();
            if let Err(e) = oxc_regular_expression::LiteralParser::new(&al, s, Some(d), Default::default()).parse() {
                let e = format!("SyntaxError: Invalid regular expression: /{s0}/{d}: {e}");
                return Err(m.erreur(&e));
            }
            let f = regress::Flags::new(d.chars().filter(|c| "imsuv".contains(*c)).map(|c| c as u32));
            // Sans `u` ni `v`, le motif se lit unité par unité, comme le texte.
            let points: Vec<u32> = if d.contains(['u', 'v']) || s.contains("(?<") { char::decode_utf16(u.iter().copied()).map(|c| c.map_or_else(|e| e.unpaired_surrogate() as u32, u32::from)).collect() } else { u.iter().map(|&x| x as u32).collect() };
            let r = match regress::Regex::from_unicode(points.into_iter(), f) {
                Ok(r) => r,
                Err(e) => {
                    let e = format!("SyntaxError: Invalid regular expression: /{s}/{d}: {e}");
                    return Err(m.erreur(&e));
                }
            };
            m.regexes.push(Rc::new(r));
            m.regex.insert(cle, m.regexes.len() as u32 - 1);
            m.regexes.len() as u32 - 1
        }
    };
    m.t.e(c, 4, ent(i as i32));
    m.t.e(c, 5, j);
    Ok(m.regexes[i as usize].clone())
}
const ASCII: u32 = 1 << 12;
const LATIN: u32 = 1 << 13;
struct Prise {
    d: usize,
    f: usize,
    l: Vec<Option<(usize, usize)>>,
    noms: Vec<(String, Option<(usize, usize)>)>,
}
/// Retient la dernière occurrence, pour les anciens `RegExp.$1` : le texte et des positions, rien n'est découpé.
fn noter(m: &mut Vm, s: R, p: &Prise) {
    m.rac[rac::REGEX_SUJET] = s;
    m.prises.clear();
    m.prises.push(Some((p.d, p.f)));
    m.prises.extend_from_slice(&p.l);
}
/// `k` : 0 l'occurrence, 1 à 9 un groupe, -2 le dernier groupe, -3 avant, -4 après, -5 le texte.
pub fn regex_derniere(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let k = val_ent(a(m, b, n, 0));
    let s = m.rac[rac::REGEX_SUJET];
    let vide = m.rac[rac::T_VIDE];
    if s == 0 {
        return Ok(vide);
    }
    let Some(&Some((d, f))) = m.prises.first() else { return Ok(if k == -5 { s } else { vide }) };
    let l = m.t.l(s, 1) as usize;
    let p = match k {
        -5 => return Ok(s),
        -3 => Some((0, d)),
        -4 => Some((f, l)),
        -2 => m.prises[1..].last().copied().flatten(),
        k => m.prises.get(k as usize).copied().flatten(),
    };
    Ok(p.map_or(vide, |p| part(m, s, Some(p))))
}
pub fn regex_entree(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let s = arg_texte(m, b, n, 0)?;
    m.rac[rac::REGEX_SUJET] = s;
    m.prises.clear();
    Ok(INDEF)
}
/// Première occurrence à partir de `d`, dans un texte à plat.
fn chercher(m: &mut Vm, r: &regress::Regex, s: R, d: usize, unicode: bool) -> Option<Prise> {
    let en = |x: regress::Match| Prise { d: x.start(), f: x.end(), l: x.captures.iter().map(|c| c.clone().map(|c| (c.start, c.end))).collect(), noms: x.named_groups().map(|(n, c)| (n.to_string(), c.map(|c| (c.start, c.end)))).collect() };
    if m.t.sorte(s) == k::T8 {
        let h = m.t.l(s, 0);
        if h & (ASCII | LATIN) == 0 {
            let b = if m.t.oct(s).is_ascii() { ASCII } else { LATIN };
            m.t.e(s, 0, h | b);
        }
        if m.t.l(s, 0) & ASCII != 0 {
            // SAFETY : tous les octets sont ASCII.
            let t = unsafe { std::str::from_utf8_unchecked(m.t.oct(s)) };
            return r.find_from_ascii(t, d).next().map(en);
        }
    }
    if m.large.0 != s || m.large.1 != m.t.epoque {
        m.large = (s, m.t.epoque, Rc::new(unites(m, s)));
    }
    let u = m.large.2.clone();
    if unicode { r.find_from_utf16(&u, d).next().map(en) } else { r.find_from_ucs2(&u, d).next().map(en) }
}
fn a_drapeau(m: &Vm, c: R, d: u8) -> bool {
    let f = m.t.l(c, 3);
    m.t.sorte(f) == k::T8 && m.t.oct(f).contains(&d)
}
/// `exec` sans fabriquer le résultat ; tient `lastIndex` à jour.
fn essayer(m: &mut Vm, o: V, c: R, s: R) -> Rs<Option<Prise>> {
    let r = compilee(m, c)?;
    let (g, y) = (a_drapeau(m, c, b'g'), a_drapeau(m, c, b'y'));
    let li = m.nom(LAST);
    let v = m.lire(o, li)?;
    let d = m.num(v)?;
    let mut d = if g || y { d } else { 0.0 };
    let u = a_drapeau(m, c, b'u') || a_drapeau(m, c, b'v');
    if u && d > 0.0 && d < m.t.l(s, 1) as f64 && m.t.sorte(s) == k::T16 {
        let (i, x) = (d as usize, m.t.uni(s));
        if (0xdc00..0xe000).contains(&x[i]) && (0xd800..0xdc00).contains(&x[i - 1]) {
            d -= 1.0;
        }
    }
    let p = if d > m.t.l(s, 1) as f64 { None } else { chercher(m, &r, s, d.max(0.0) as usize, u).filter(|p| !y || p.d == d as usize) };
    if let Some(p) = &p {
        noter(m, s, p);
    }
    if g || y {
        m.ecrire(o, li, ent(p.as_ref().map_or(0, |p| p.f as i32)))?;
    }
    Ok(p)
}
fn part(m: &mut Vm, s: R, p: Option<(usize, usize)>) -> V {
    p.map_or(INDEF, |(d, f)| sous_texte(m, s, d as u32, f as u32))
}
fn groupes(m: &mut Vm, p: &Prise, mut part: impl FnMut(&mut Vm, Option<(usize, usize)>) -> V) -> V {
    if p.noms.is_empty() {
        return INDEF;
    }
    let f = m.forme_racine(NUL, 4);
    let o = m.objet_de(f);
    for (n, x) in &p.noms {
        let (c, v) = (m.nom(n), part(m, *x));
        if v != INDEF || m.propre(o, c).is_none() {
            m.definir(o, c, v, 0);
        }
    }
    o
}
fn resultat(m: &mut Vm, s: R, p: &Prise, positions: bool) -> R {
    let t = m.tableau(p.l.len() as u32 + 1);
    let v = part(m, s, Some((p.d, p.f)));
    m.pousser(t, v);
    for x in &p.l {
        let v = part(m, s, *x);
        m.pousser(t, v);
    }
    let g = groupes(m, &p, |m, x| part(m, s, x));
    for (n, v) in [("index", ent(p.d as i32)), ("input", s), ("groups", g)] {
        let c = m.nom(n);
        m.definir(t, c, v, 0);
    }
    if positions {
        let paire = |m: &mut Vm, x: Option<(usize, usize)>| match x {
            Some((d, f)) => {
                let v = m.tableau(2);
                m.pousser(v, ent(d as i32));
                m.pousser(v, ent(f as i32));
                v
            }
            None => INDEF,
        };
        let i = m.tableau(0);
        for x in std::iter::once(&Some((p.d, p.f))).chain(&p.l) {
            let v = paire(m, *x);
            m.pousser(i, v);
        }
        let g = groupes(m, p, paire);
        let c = m.nom("groups");
        m.definir(i, c, g, 0);
        let c = m.nom("indices");
        m.definir(t, c, i, 0);
    }
    t
}
fn cette_regex(m: &mut Vm, b: u32) -> Rs<(V, R)> {
    let o = m.pl(b);
    match regex_de(m, o) {
        Some(c) => Ok((o, c)),
        None => Err(m.erreur("TypeError: RegExp.prototype method called on incompatible receiver")),
    }
}
pub fn exec(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (o, c) = cette_regex(m, b)?;
    let s = arg_texte(m, b, n, 0)?;
    let d = a_drapeau(m, c, b'd');
    Ok(essayer(m, o, c, s)?.map_or(NUL, |p| resultat(m, s, &p, d)))
}
pub fn test(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (o, c) = cette_regex(m, b)?;
    let s = arg_texte(m, b, n, 0)?;
    Ok(bool_v(essayer(m, o, c, s)?.is_some()))
}
pub fn regex_source(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    let o = m.pl(b);
    let Some(c) = regex_de(m, o) else {
        if o == m.rac[rac::P_REGEX] {
            return Ok(m.t.texte("(?:)"));
        }
        return Err(m.erreur("TypeError: RegExp.prototype.source getter called on non-RegExp object"));
    };
    let s = unites(m, m.t.l(c, 2));
    if s.is_empty() {
        return Ok(m.t.texte("(?:)"));
    }
    let (mut r, mut ech, mut classe) = (Vec::with_capacity(s.len()), false, false);
    for x in s {
        let fin = match x {
            0xa => Some("n"),
            0xd => Some("r"),
            0x2028 => Some("u2028"),
            0x2029 => Some("u2029"),
            _ => None,
        };
        if let Some(f) = fin {
            if !ech {
                r.push(b'\\' as u16);
            }
            r.extend(f.encode_utf16());
        } else {
            if x == b'/' as u16 && !ech && !classe {
                r.push(b'\\' as u16);
            }
            r.push(x);
        }
        if !ech {
            classe = (classe || x == b'[' as u16) && x != b']' as u16;
        }
        ech = x == b'\\' as u16 && !ech;
    }
    Ok(m.t.texte16(&r))
}
/// Le `flags` de la norme : il interroge une à une les propriétés de l'objet, quel qu'il soit.
pub fn regex_flags(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    let o = m.pl(b);
    if !m.t.est_objet(o) {
        return Err(m.erreur("TypeError: RegExp.prototype.flags getter called on non-object"));
    }
    let mut r = String::new();
    for (nom, c) in [("hasIndices", 'd'), ("global", 'g'), ("ignoreCase", 'i'), ("multiline", 'm'), ("dotAll", 's'), ("unicode", 'u'), ("unicodeSets", 'v'), ("sticky", 'y')] {
        let n = m.nom_fixe(nom);
        let v = m.lire(o, n)?;
        if m.vrai(v) {
            r.push(c);
        }
    }
    Ok(m.t.texte(&r))
}
pub fn regex_texte(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    let o = m.pl(b);
    if !m.t.est_objet(o) {
        return Err(m.erreur("TypeError: RegExp.prototype.toString called on non-object"));
    }
    let mut l = vec![b'/' as u16];
    for nom in ["source", "flags"] {
        let n = m.nom_fixe(nom);
        let v = m.lire(o, n)?;
        let v = m.txt(v)?;
        let v = m.t.plat(v);
        l.extend(unites(m, v));
        if nom == "source" {
            l.push(b'/' as u16);
        }
    }
    Ok(m.t.texte16(&l))
}
/// Drapeaux écrits d'une expression régulière, `undefined` pour autre chose.
pub fn regex_drapeaux(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let o = a(m, b, n, 0);
    Ok(regex_de(m, o).map_or(INDEF, |c| m.t.l(c, 3)))
}
/// Symboles des opérations que la page peut remplacer, dans l'ordre de `REGEX_ORIGINE`.
pub const OPERATIONS: [&str; 5] = ["match", "matchAll", "replace", "search", "split"];
/// Garde ce que sont à l'origine les membres de `RegExp.prototype` que consultent ces opérations :
/// [nom, valeur]*, les cinq symboles d'abord.
pub fn regex_figer(m: &mut Vm, _: u32, _: u32, _: bool) -> Res {
    let p = m.rac[rac::P_REGEX];
    let sym = m.nom("Symbol");
    let sym = m.lire(m.rac[rac::GLOBJ], sym)?;
    let mut cles = vec![];
    for n in OPERATIONS {
        let n = m.nom(n);
        let s = m.lire(sym, n)?;
        cles.push(s);
    }
    for n in ["exec", "flags", "global", "unicode", "constructor"] {
        cles.push(m.nom(n));
    }
    let mut l = vec![];
    for c in cles {
        let f = m.t.l(p, 1);
        let x = m.chercher(f, c).map(|x| m.lire_case(p, m.lignes(f), x & CASE));
        l.extend([c, x.unwrap_or(INDEF)]);
    }
    let l = vals_de(m, &l);
    m.rac[rac::REGEX_ORIGINE] = l;
    Ok(INDEF)
}
/// Une expression régulière sans rien de changé : les méthodes natives font alors ce que dit la norme
/// sans passer par ses propriétés.
fn intacte(m: &mut Vm, x: V) -> bool {
    let orig = m.rac[rac::REGEX_ORIGINE];
    if orig == 0 {
        // Pendant `base.js`, rien n'a pu être changé.
        return regex_de(m, x).is_some();
    }
    if regex_de(m, x).is_none() || m.proto_de(x) != m.rac[rac::P_REGEX] || m.nombre(m.t.l(x, 1)) != 2 {
        return false;
    }
    let p = m.rac[rac::P_REGEX];
    let f = m.t.l(p, 1);
    (0..m.t.l(orig, 1) / 2).all(|i| {
        let (c, v) = (m.t.l(orig, 2 + 2 * i as usize), m.t.l(orig, 3 + 2 * i as usize));
        m.case(f, c).is_some_and(|x| m.lire_case(p, m.lignes(f), x & CASE) == v)
    })
}
pub fn regex_intacte(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let x = a(m, b, n, 0);
    Ok(bool_v(intacte(m, x)))
}
fn invoquer(m: &mut Vm, x: V, op: usize, s: V) -> Res {
    let c = m.t.l(m.rac[rac::REGEX_ORIGINE], 2 + 2 * op);
    let f = m.lire(x, c)?;
    m.appeler(f, x, &[s])
}
/// `s.replace(x, …)` et les siennes : si `x` est un objet qui sait faire l'opération, c'est lui qui la fait.
fn deleguer(m: &mut Vm, b: u32, n: u32, op: usize, reste: u32) -> Rs<Option<V>> {
    let ceci = m.pl(b);
    if matches!(ceci, INDEF | NUL) {
        let e = format!("TypeError: String.prototype.{} called on null or undefined", OPERATIONS[op]);
        return Err(m.erreur(&e));
    }
    let x = a(m, b, n, 0);
    if !m.t.est_objet(x) || m.rac[rac::REGEX_ORIGINE] == 0 || intacte(m, x) {
        return Ok(None);
    }
    let s = m.t.l(m.rac[rac::REGEX_ORIGINE], 2 + 2 * op);
    let f = m.lire(x, s)?;
    if matches!(f, INDEF | NUL) {
        return Ok(None);
    }
    let mut l = vec![ceci];
    l.extend((1..=reste).map(|i| a(m, b, n, i)));
    m.appeler(f, x, &l).map(Some)
}
/// `compile` : la même expression régulière, avec un autre motif.
pub fn regex_refaire(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (o, mut s, mut d) = (a(m, b, n, 0), a(m, b, n, 1), a(m, b, n, 2));
    if let Some(c) = regex_de(m, s) {
        (s, d) = (m.t.l(c, 2), m.t.l(c, 3));
    }
    let vide = m.rac[rac::T_VIDE];
    let s = if s == INDEF { vide } else { m.txt(s)? };
    let s = m.t.plat(s);
    let d = if d == INDEF { vide } else { m.txt(d)? };
    let d = m.t.plat(d);
    let c = vals_de(m, &[s, d, ent(0), ent(-1)]);
    compilee(m, c)?;
    let cle = m.rac[rac::S_INTERNE];
    m.definir(o, cle, c, CACHEE);
    Ok(o)
}
/// Position suivante après une occurrence vide.
fn avancer(m: &mut Vm, s: R, i: usize, u: bool) -> usize {
    let t = u && m.t.sorte(s) == k::T16 && m.t.uni(s).get(i).is_some_and(|c| (0xd800..0xdc00).contains(c));
    i + 1 + t as usize
}
/// Toutes les occurrences.
fn toutes(m: &mut Vm, c: R, s: R, de: usize) -> Rs<Vec<Prise>> {
    let r = compilee(m, c)?;
    let (u, y) = (a_drapeau(m, c, b'u') || a_drapeau(m, c, b'v'), a_drapeau(m, c, b'y'));
    let (mut i, mut l) = (de, vec![]);
    while i <= m.t.l(s, 1) as usize {
        let Some(p) = chercher(m, &r, s, i, u).filter(|p| !y || p.d == i) else { break };
        i = if p.f == p.d { avancer(m, s, p.f, u) } else { p.f };
        l.push(p);
    }
    if let Some(p) = l.last() {
        noter(m, s, p);
    }
    Ok(l)
}
/// Morceaux de textes recollés.
struct Colle(Vec<u8>, Vec<u16>, bool);
impl Colle {
    fn new() -> Colle {
        Colle(vec![], vec![], false)
    }
    fn large(&mut self) {
        if !self.2 {
            self.1 = self.0.iter().map(|&c| c as u16).collect();
            self.2 = true;
        }
    }
    fn part(&mut self, m: &Vm, s: R, d: usize, f: usize) {
        if m.t.sorte(s) == k::T8 {
            let o = &m.t.oct(s)[d..f];
            if self.2 { self.1.extend(o.iter().map(|&c| c as u16)) } else { self.0.extend(o) }
        } else {
            self.large();
            self.1.extend(&m.t.uni(s)[d..f]);
        }
    }
    fn unite(&mut self, c: u16) {
        if c > 255 {
            self.large();
        }
        if self.2 { self.1.push(c) } else { self.0.push(c as u8) }
    }
    fn fin(self, m: &mut Vm) -> R {
        if self.2 { m.t.texte16(&self.1) } else { m.t.texte8(&self.0) }
    }
}
/// Développe `$1`, `$&`, `$<nom>`…
fn modele(m: &mut Vm, o: &mut Colle, t: &[u16], s: R, p: &Prise) {
    let l = m.t.l(s, 1) as usize;
    let mut i = 0;
    while i < t.len() {
        if t[i] != b'$' as u16 || i + 1 >= t.len() {
            o.unite(t[i]);
            i += 1;
            continue;
        }
        let c = char::from_u32(t[i + 1] as u32).unwrap_or(' ');
        i += 2;
        match c {
            '$' => o.unite(b'$' as u16),
            '&' => o.part(m, s, p.d, p.f),
            '`' => o.part(m, s, 0, p.d),
            '\'' => o.part(m, s, p.f, l),
            '0'..='9' => {
                let x = c as usize - 48;
                let y = t.get(i).filter(|c| (48..58).contains(*c)).map(|&c| x * 10 + c as usize - 48).filter(|&y| y > 0 && y <= p.l.len());
                let n = y.unwrap_or(x);
                if n == 0 || n > p.l.len() {
                    o.unite(b'$' as u16);
                    o.unite(c as u16);
                    continue;
                }
                i += y.is_some() as usize;
                if let Some((d, f)) = p.l[n - 1] {
                    o.part(m, s, d, f);
                }
            }
            '<' if !p.noms.is_empty() && t[i..].contains(&(b'>' as u16)) => {
                let f = i + t[i..].iter().position(|&c| c == b'>' as u16).unwrap();
                let n = String::from_utf16_lossy(&t[i..f]);
                i = f + 1;
                if let Some((d, f)) = p.noms.iter().find(|x| x.0 == n && x.1.is_some()).and_then(|x| x.1) {
                    o.part(m, s, d, f);
                }
            }
            _ => {
                o.unite(b'$' as u16);
                i -= 1;
            }
        }
    }
}
fn remplacer(m: &mut Vm, b: u32, n: u32, tous: bool) -> Res {
    let (x, y) = (a(m, b, n, 0), a(m, b, n, 1));
    let s = ce_texte(m, b)?;
    let prises = if let Some(c) = regex_de(m, x).filter(|_| intacte(m, x)) {
        if a_drapeau(m, c, b'g') {
            let li = m.nom(LAST);
            m.ecrire(x, li, ent(0))?;
            toutes(m, c, s, 0)?
        } else {
            if tous {
                return Err(m.erreur("TypeError: replaceAll must be called with a global RegExp"));
            }
            essayer(m, x, c, s)?.into_iter().collect()
        }
    } else {
        let x = m.txt(x)?;
        let x = m.t.plat(x);
        let lx = m.t.l(x, 1) as usize;
        let (mut l, mut i) = (vec![], 0);
        while i <= m.t.l(s, 1) as usize {
            let Some(d) = position(m, s, x, i) else { break };
            l.push(Prise { d, f: d + lx, l: vec![], noms: vec![] });
            i = d + lx.max(1);
            if !tous {
                break;
            }
        }
        l
    };
    let f = m.appelable(y);
    let t = if f { vec![] } else { let y = m.txt(y)?; unites(m, y) };
    if prises.is_empty() {
        return Ok(s);
    }
    let simple = !t.contains(&(b'$' as u16));
    let (mut o, mut i) = (Colle::new(), 0);
    for p in &prises {
        o.part(m, s, i, p.d);
        i = p.f;
        if f {
            let mut l = vec![part(m, s, Some((p.d, p.f)))];
            for x in &p.l {
                l.push(part(m, s, *x));
            }
            l.extend([ent(p.d as i32), s]);
            let g = groupes(m, &p, |m, x| part(m, s, x));
            if g != INDEF {
                l.push(g);
            }
            let r = m.appeler(y, INDEF, &l)?;
            let r = m.txt(r)?;
            let r = m.t.plat(r);
            let n = m.t.l(r, 1) as usize;
            o.part(m, r, 0, n);
        } else if simple {
            t.iter().for_each(|&c| o.unite(c));
        } else {
            modele(m, &mut o, &t, s, p);
        }
    }
    let l = m.t.l(s, 1) as usize;
    o.part(m, s, i, l);
    Ok(o.fin(m))
}
/// `s.replace(x, …)` quand `x` définit lui-même l'opération (`Symbol.replace`…) : laissé de côté.
pub fn replace(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    if let Some(r) = deleguer(m, b, n, 2, 1)? {
        return Ok(r);
    }
    remplacer(m, b, n, false)
}
pub fn replace_all(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let x = a(m, b, n, 0);
    if m.t.est_objet(x) && !intacte(m, x) && !matches!(m.pl(b), INDEF | NUL) && est_regex(m, x)? {
        let c = m.nom_fixe("flags");
        let d = m.lire(x, c)?;
        if matches!(d, INDEF | NUL) {
            return Err(m.erreur("TypeError: replaceAll: flags is null or undefined"));
        }
        let d = m.txt(d)?;
        if !m.rust(d).contains('g') {
            return Err(m.erreur("TypeError: replaceAll must be called with a global RegExp"));
        }
    }
    if let Some(r) = deleguer(m, b, n, 2, 1)? {
        return Ok(r);
    }
    remplacer(m, b, n, true)
}
/// `IsRegExp`.
fn est_regex(m: &mut Vm, x: V) -> Rs<bool> {
    if !m.t.est_objet(x) {
        return Ok(false);
    }
    if m.rac[rac::REGEX_ORIGINE] != 0 {
        let s = m.t.l(m.rac[rac::REGEX_ORIGINE], 2);
        let v = m.lire(x, s)?;
        if v != INDEF {
            return Ok(m.vrai(v));
        }
    }
    Ok(regex_de(m, x).is_some())
}
fn en_regex(m: &mut Vm, b: u32, n: u32, dr: &str) -> Rs<(V, R)> {
    let x = a(m, b, n, 0);
    if let Some(c) = regex_de(m, x).filter(|_| intacte(m, x)) {
        return Ok((x, c));
    }
    let x = if x == INDEF { m.rac[rac::T_VIDE] } else { m.txt(x)? };
    let x = m.t.plat(x);
    let d = m.nom(dr);
    let o = regex_neuve(m, x, d)?;
    let c = regex_de(m, o).unwrap();
    Ok((o, c))
}
pub fn match_(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    if let Some(r) = deleguer(m, b, n, 0, 0)? {
        return Ok(r);
    }
    let s = ce_texte(m, b)?;
    let (o, c) = en_regex(m, b, n, "")?;
    if !intacte(m, o) {
        return invoquer(m, o, 0, s);
    }
    if !a_drapeau(m, c, b'g') {
        let d = a_drapeau(m, c, b'd');
        return Ok(essayer(m, o, c, s)?.map_or(NUL, |p| resultat(m, s, &p, d)));
    }
    let li = m.nom(LAST);
    m.ecrire(o, li, ent(0))?;
    let l = toutes(m, c, s, 0)?;
    if l.is_empty() {
        return Ok(NUL);
    }
    let t = m.tableau(l.len() as u32);
    for p in l {
        let v = part(m, s, Some((p.d, p.f)));
        m.pousser(t, v);
    }
    Ok(t)
}
pub fn search(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    if let Some(r) = deleguer(m, b, n, 3, 0)? {
        return Ok(r);
    }
    let s = ce_texte(m, b)?;
    let (o, c) = en_regex(m, b, n, "")?;
    if !intacte(m, o) {
        return invoquer(m, o, 3, s);
    }
    let r = compilee(m, c)?;
    let u = a_drapeau(m, c, b'u') || a_drapeau(m, c, b'v');
    let y = a_drapeau(m, c, b'y');
    Ok(ent(chercher(m, &r, s, 0, u).filter(|p| !y || p.d == 0).map_or(-1, |p| p.d as i32)))
}
pub fn split(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    if let Some(r) = deleguer(m, b, n, 4, 1)? {
        return Ok(r);
    }
    let s = ce_texte(m, b)?;
    let (x, max) = (a(m, b, n, 0), a(m, b, n, 1));
    let max = if max == INDEF { u32::MAX } else { Vm::i32_de(m.num(max)?) as u32 };
    // Le séparateur est converti (une seule fois) avant que la limite soit examinée.
    let x = if x == INDEF || regex_de(m, x).is_some() { x } else { m.txt(x)? };
    let t = m.tableau(0);
    if max == 0 {
        return Ok(t);
    }
    if x == INDEF {
        m.pousser(t, s);
        return Ok(t);
    }
    let l = m.t.l(s, 1) as usize;
    let mut i = 0;
    if let Some(c) = regex_de(m, x).filter(|_| intacte(m, x)) {
        let r = compilee(m, c)?;
        let u = a_drapeau(m, c, b'u') || a_drapeau(m, c, b'v');
        if l == 0 {
            if chercher(m, &r, s, 0, u).is_none() {
                m.pousser(t, s);
            }
            return Ok(t);
        }
        let mut q = 0;
        while q < l {
            let Some(p) = chercher(m, &r, s, q, u) else { break };
            if p.d >= l {
                break;
            }
            // Une occurrence vide juste après la coupe précédente ne coupe rien.
            if p.f == i || (p.f == p.d && p.d == i) {
                q = avancer(m, s, q.max(p.d), u);
                continue;
            }
            let v = part(m, s, Some((i, p.d)));
            m.pousser(t, v);
            for g in &p.l {
                if m.t.l(t, 4) >= max {
                    return Ok(t);
                }
                let v = part(m, s, *g);
                m.pousser(t, v);
            }
            if m.t.l(t, 4) >= max {
                return Ok(t);
            }
            i = p.f;
            q = if p.f == p.d { avancer(m, s, p.f, u) } else { p.f };
        }
    } else {
        let x = m.txt(x)?;
        let x = m.t.plat(x);
        let lx = m.t.l(x, 1) as usize;
        if lx == 0 {
            for i in 0..(l as u32).min(max) {
                let v = m.caractere(s, i);
                m.pousser(t, v);
            }
            return Ok(t);
        }
        while let Some(d) = position(m, s, x, i) {
            let v = part(m, s, Some((i, d)));
            m.pousser(t, v);
            if m.t.l(t, 4) >= max {
                return Ok(t);
            }
            i = d + lx;
        }
    }
    let v = part(m, s, Some((i, l)));
    m.pousser(t, v);
    Ok(t)
}

// ---- JSON ----
fn citer(o: &mut String, m: &mut Vm, s: R) {
    o.push('"');
    let s = m.t.plat(s);
    if m.t.sorte(s) == k::T8 && m.t.oct(s).iter().all(|&c| (32..127).contains(&c) && c != b'"' && c != b'\\') {
        // SAFETY : ASCII, vérifié à l'instant.
        o.push_str(unsafe { std::str::from_utf8_unchecked(m.t.oct(s)) });
    } else {
        for c in char::decode_utf16(unites(m, s)) {
            match c {
                Ok('"') => o.push_str("\\\""),
                Ok('\\') => o.push_str("\\\\"),
                Ok('\n') => o.push_str("\\n"),
                Ok('\r') => o.push_str("\\r"),
                Ok('\t') => o.push_str("\\t"),
                Ok('\u{8}') => o.push_str("\\b"),
                Ok('\u{c}') => o.push_str("\\f"),
                Ok(c) if c < ' ' => o.push_str(&format!("\\u{:04x}", c as u32)),
                Ok(c) => o.push(c),
                Err(e) => o.push_str(&format!("\\u{:04x}", e.unpaired_surrogate())),
            }
        }
    }
    o.push('"');
}
struct Ecrit {
    o: String,
    retrait: String,
    f: V,
    /// Clés permises, s'il y en a une liste.
    cles: Option<Vec<R>>,
    en_cours: Vec<V>,
    a_json: R,
}
/// Faux : valeur sans équivalent.
fn json(m: &mut Vm, e: &mut Ecrit, tenant: V, cle: V, v: V) -> Rs<bool> {
    let mut v = v;
    if m.t.est_objet(v) || m.t.est(v, k::BIG) {
        let f = m.lire(v, e.a_json)?;
        if m.appelable(f) {
            let c = m.txt(cle)?;
            v = m.appeler(f, v, &[c])?;
        }
    }
    if e.f != 0 {
        let c = m.txt(cle)?;
        v = m.appeler(e.f, tenant, &[c, v])?;
    }
    if m.t.est(v, k::OBJ) {
        if let Some(x) = m.propre(v, m.rac[rac::S_INTERNE]) {
            let p = m.proto_de(v);
            // `JSON.rawJSON` : son texte, tel quel.
            if p == NUL && m.t.est_texte(x) {
                e.o.push_str(&m.rust(x));
                return Ok(true);
            }
            // Un nombre ou un texte emballé est reconverti, ce qui peut appeler la page.
            if m.rac[rac::P_NUM] == p {
                let y = m.num(v)?;
                v = m.t.nombre(y);
            } else if m.rac[rac::P_TXT] == p {
                v = m.txt(v)?;
            } else if m.rac[rac::P_BOOL] == p || m.rac[rac::P_BIG] == p {
                v = x;
            }
        }
    }
    match v {
        NUL => e.o.push_str("null"),
        VRAI => e.o.push_str("true"),
        FAUX => e.o.push_str("false"),
        INDEF | TROU => return Ok(false),
        _ if est_ent(v) => e.o.push_str(&val_ent(v).to_string()),
        _ if m.t.est_texte(v) => citer(&mut e.o, m, v),
        _ if m.t.est(v, k::BIG) => return Err(m.erreur("TypeError: Do not know how to serialize a BigInt")),
        _ if m.t.est(v, k::NUM) => {
            let x = m.t.lire_reel(v);
            e.o.push_str(&if x.is_finite() { crate::vm::ecrire_nombre(x) } else { "null".into() });
        }
        _ if !m.t.est_objet(v) || m.appelable(v) => return Ok(false),
        _ => {
            if e.en_cours.contains(&v) {
                return Err(m.erreur("TypeError: Converting circular structure to JSON"));
            }
            if e.en_cours.len() > 3000 {
                return Err(m.erreur("RangeError: Maximum call stack size exceeded"));
            }
            e.en_cours.push(v);
            let mut x = v;
            while m.t.est(x, k::PROXY) {
                x = m.t.l(x, 3);
            }
            let saut = if e.retrait.is_empty() { String::new() } else { format!("\n{}", e.retrait.repeat(e.en_cours.len())) };
            let fin = if e.retrait.is_empty() { String::new() } else { format!("\n{}", e.retrait.repeat(e.en_cours.len() - 1)) };
            if m.t.est(x, k::TAB) && m.t.l(x, 0) & ARGS == 0 {
                e.o.push('[');
                let n = m.lire(v, m.rac[rac::A_LENGTH])?;
                let n = m.num(n)? as u32;
                for i in 0..n {
                    if i > 0 {
                        e.o.push(',');
                    }
                    e.o.push_str(&saut);
                    let y = if x == v && m.simple(v) { m.el(v, i) } else { let c = m.txt_ent(i as i32); let c = m.t.atome(c); m.lire(v, c)? };
                    if !json(m, e, v, ent(i as i32), if y == TROU { INDEF } else { y })? {
                        e.o.push_str("null");
                    }
                }
                if n > 0 {
                    e.o.push_str(&fin);
                }
                e.o.push(']');
            } else {
                e.o.push('{');
                let simple = m.t.est(v, k::OBJ) && m.t.l(v, 0) & GLOBAL == 0 && m.t.l(m.t.l(v, 1), 0) & SPECIALE == 0;
                let l = match &e.cles {
                    Some(l) => l.clone(),
                    None if simple => { let l = m.cles(m.t.l(v, 1)); (0..m.t.l(l, 1) as usize).map(|i| m.t.l(l, 2 + i)).collect() }
                    None => objets::cles_de(m, v, false)?,
                };
                let mut n = 0;
                for c in l {
                    let y = if simple && e.cles.is_none() { match m.propre(v, c) { Some(y) => y, None => continue } } else { m.lire(v, c)? };
                    let avant = e.o.len();
                    if n > 0 {
                        e.o.push(',');
                    }
                    e.o.push_str(&saut);
                    citer(&mut e.o, m, c);
                    e.o.push_str(if e.retrait.is_empty() { ":" } else { ": " });
                    if json(m, e, v, c, y)? { n += 1 } else { e.o.truncate(avant) }
                }
                if n > 0 {
                    e.o.push_str(&fin);
                }
                e.o.push('}');
            }
            e.en_cours.pop();
        }
    }
    Ok(true)
}
pub fn json_stringify(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (v, f, r) = (a(m, b, n, 0), a(m, b, n, 1), a(m, b, n, 2));
    let mut r = r;
    // `space` emballé : converti comme une valeur ordinaire.
    if m.t.est(r, k::OBJ) && m.propre(r, m.rac[rac::S_INTERNE]).is_some() {
        let p = m.proto_de(r);
        if m.rac[rac::P_NUM] == p {
            let y = m.num(r)?;
            r = m.t.nombre(y);
        } else if m.rac[rac::P_TXT] == p {
            r = m.txt(r)?;
        }
    }
    let retrait = if m.t.est_texte(r) { m.rust(r).chars().take(10).collect() } else if m.reel_de(r).is_some() { " ".repeat(m.num(r)?.clamp(0.0, 10.0) as usize) } else { String::new() };
    let mut x = f;
    while m.t.est(x, k::PROXY) {
        x = m.proxy(x)?.0;
    }
    let cles = if m.t.est(x, k::TAB) && m.t.l(x, 0) & ARGS == 0 {
        let mut l = vec![];
        let long = m.lire(f, m.rac[rac::A_LENGTH])?;
        let long = m.num(long)?.max(0.0).min(1e7) as u32;
        for i in 0..long {
            let c = m.txt_ent(i as i32);
            let c = m.t.atome(c);
            let v = m.lire(f, c)?;
            // Seuls les textes et les nombres, emballés ou non, désignent une clé.
            let emballe = m.t.est(v, k::OBJ) && m.propre(v, m.rac[rac::S_INTERNE]).is_some() && [rac::P_TXT, rac::P_NUM].contains(&{
                let p = m.proto_de(v);
                if m.rac[rac::P_TXT] == p { rac::P_TXT } else if m.rac[rac::P_NUM] == p { rac::P_NUM } else { 0 }
            });
            if !(m.t.est_texte(v) || m.reel_de(v).is_some() || emballe) {
                continue;
            }
            let v = m.txt(v)?;
            let c = m.cle(v)?;
            if !l.contains(&c) {
                l.push(c);
            }
        }
        Some(l)
    } else {
        None
    };
    let a_json = m.nom("toJSON");
    let mut e = Ecrit { o: String::new(), retrait, f: if m.appelable(f) { f } else { 0 }, cles, en_cours: vec![], a_json };
    let vide = m.rac[rac::T_VIDE];
    let t = m.objet();
    m.definir(t, vide, v, 0);
    Ok(if json(m, &mut e, t, vide, v)? { m.t.texte(&e.o) } else { INDEF })
}
struct Lu<'a> {
    o: &'a [u8],
    i: usize,
    prof: u32,
}
impl Lu<'_> {
    fn blancs(&mut self) {
        while self.o.get(self.i).is_some_and(|c| b" \n\r\t".contains(c)) {
            self.i += 1;
        }
    }
    fn faux(&self, m: &mut Vm) {
        let s = match self.o.get(self.i) {
            Some(_) => {
                let c = String::from_utf8_lossy(&self.o[self.i..(self.i + 4).min(self.o.len())]).chars().next().unwrap_or(' ');
                format!("SyntaxError: Unexpected token '{c}' in JSON at position {}", self.i)
            }
            None => "SyntaxError: Unexpected end of JSON input".into(),
        };
        m.erreur(&s)
    }
    fn mot(&mut self, m: &mut Vm, s: &str, v: V) -> Res {
        if self.o[self.i..].starts_with(s.as_bytes()) {
            self.i += s.len();
            return Ok(v);
        }
        Err(self.faux(m))
    }
    fn texte(&mut self, m: &mut Vm, cle: bool) -> Res {
        if self.o.get(self.i) != Some(&b'"') {
            return Err(self.faux(m));
        }
        self.i += 1;
        let d = self.i;
        while self.o.get(self.i).is_some_and(|&c| c != b'"' && c != b'\\' && c >= 32) {
            self.i += 1;
        }
        // SAFETY : découpé dans un texte UTF-8, sur des frontières ASCII.
        let s = unsafe { std::str::from_utf8_unchecked(&self.o[d..self.i]) };
        if self.o.get(self.i) == Some(&b'"') {
            self.i += 1;
            return Ok(if cle { m.nom(s) } else { m.t.texte(s) });
        }
        let mut u: Vec<u16> = s.encode_utf16().collect();
        loop {
            match self.o.get(self.i) {
                Some(b'"') => break,
                Some(b'\\') => {
                    self.i += 1;
                    let c = *self.o.get(self.i).unwrap_or(&0);
                    let x = match c {
                        b'"' | b'\\' | b'/' => c as u16,
                        b'b' => 8,
                        b'f' => 12,
                        b'n' => 10,
                        b'r' => 13,
                        b't' => 9,
                        b'u' => {
                            let h = self.o.get(self.i + 1..self.i + 5).filter(|h| h.iter().all(u8::is_ascii_hexdigit)).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u16::from_str_radix(h, 16).ok());
                            let Some(h) = h else { return Err(self.faux(m)) };
                            self.i += 4;
                            h
                        }
                        _ => return Err(self.faux(m)),
                    };
                    u.push(x);
                    self.i += 1;
                }
                Some(&c) if c >= 32 => {
                    let d = self.i;
                    while self.o.get(self.i).is_some_and(|&c| c != b'"' && c != b'\\' && c >= 32) {
                        self.i += 1;
                    }
                    // SAFETY : comme plus haut.
                    u.extend(unsafe { std::str::from_utf8_unchecked(&self.o[d..self.i]) }.encode_utf16());
                }
                _ => return Err(self.faux(m)),
            }
        }
        self.i += 1;
        let r = m.t.texte16(&u);
        Ok(if cle { m.t.atome(r) } else { r })
    }
    fn valeur(&mut self, m: &mut Vm) -> Res {
        self.blancs();
        match self.o.get(self.i) {
            Some(b'"') => self.texte(m, false),
            Some(b't') => self.mot(m, "true", VRAI),
            Some(b'f') => self.mot(m, "false", FAUX),
            Some(b'n') => self.mot(m, "null", NUL),
            Some(c @ (b'[' | b'{')) => {
                let tab = *c == b'[';
                self.prof += 1;
                if self.prof > 3000 {
                    return Err(m.erreur("RangeError: Maximum call stack size exceeded"));
                }
                self.i += 1;
                let r = if tab { m.tableau(0) } else { m.objet() };
                self.blancs();
                let fin = if tab { b']' } else { b'}' };
                if self.o.get(self.i) == Some(&fin) {
                    self.i += 1;
                    self.prof -= 1;
                    return Ok(r);
                }
                loop {
                    if tab {
                        let v = self.valeur(m)?;
                        m.pousser(r, v);
                    } else {
                        self.blancs();
                        let c = self.texte(m, true)?;
                        self.blancs();
                        if self.o.get(self.i) != Some(&b':') {
                            return Err(self.faux(m));
                        }
                        self.i += 1;
                        let v = self.valeur(m)?;
                        m.definir(r, c, v, 0);
                    }
                    self.blancs();
                    match self.o.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(c) if *c == fin => break,
                        _ => return Err(self.faux(m)),
                    }
                }
                self.i += 1;
                self.prof -= 1;
                Ok(r)
            }
            Some(b'-' | b'0'..=b'9') => {
                let d = self.i;
                let o = self.o;
                let chiffres = |mut i: usize| {
                    while o.get(i).is_some_and(u8::is_ascii_digit) {
                        i += 1
                    }
                    i
                };
                self.i += (o[d] == b'-') as usize;
                let e = chiffres(self.i);
                if e == self.i || (o[self.i] == b'0' && e > self.i + 1) {
                    self.i = (self.i + 1).min(e);
                    return Err(self.faux(m));
                }
                self.i = e;
                if e - d < 10 && !o.get(e).is_some_and(|c| b".eE".contains(c)) && o[d] != b'-' {
                    return Ok(ent(o[d..e].iter().fold(0, |x, c| x * 10 + (c - 48) as i32)));
                }
                if o.get(self.i) == Some(&b'.') {
                    let f = chiffres(self.i + 1);
                    if f == self.i + 1 {
                        self.i = f;
                        return Err(self.faux(m));
                    }
                    self.i = f;
                }
                if o.get(self.i).is_some_and(|c| b"eE".contains(c)) {
                    let j = self.i + 1 + o.get(self.i + 1).is_some_and(|c| b"+-".contains(c)) as usize;
                    let f = chiffres(j);
                    self.i = f;
                    if f == j {
                        return Err(self.faux(m));
                    }
                }
                let x: f64 = std::str::from_utf8(&o[d..self.i]).unwrap().parse().unwrap();
                Ok(m.t.nombre(x))
            }
            _ => Err(self.faux(m)),
        }
    }
}
pub fn json_parse(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let s = arg_texte(m, b, n, 0)?;
    let s = m.rust(s);
    let mut l = Lu { o: s.as_bytes(), i: 0, prof: 0 };
    let v = l.valeur(m)?;
    l.blancs();
    if l.i < l.o.len() {
        return Err(l.faux(m));
    }
    let f = a(m, b, n, 1);
    if !m.appelable(f) {
        return Ok(v);
    }
    // La révision (avec la source de chaque valeur) est écrite dans `base.js`.
    let texte = arg_texte(m, b, n, 0)?;
    let revivre = m.rac[rac::REVIVRE];
    m.appeler(revivre, INDEF, &[texte, f])
}
