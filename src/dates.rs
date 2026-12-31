//! Dates : millisecondes depuis 1970, heure locale du système. La valeur est l'état interne de l'objet.
use crate::natif::a;
use crate::tas::*;
use crate::vm::{rac, Res, Vm, CACHEE};

const JOUR: f64 = 86_400_000.0;
const MOIS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const JOURS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

fn jours(a: f64, m: f64) -> f64 {
    // Jours entre 1970 et le premier du mois (algorithme du calendrier civil décalé en mars).
    let (a, m) = (a + (m / 12.0).floor(), m.rem_euclid(12.0));
    let y = if m < 2.0 { a - 1.0 } else { a };
    let mp = (m + 10.0) % 12.0;
    let ere = (y / 400.0).floor();
    let ya = y - ere * 400.0;
    let ja = ((153.0 * mp + 2.0) / 5.0).floor();
    ere * 146097.0 + ya * 365.0 + (ya / 4.0).floor() - (ya / 100.0).floor() + ja - 719468.0
}
/// (année, mois 0-11, jour, jour de semaine, h, min, s, ms)
fn champs(t: f64) -> [f64; 8] {
    let j = (t / JOUR).floor();
    let r = t - j * JOUR;
    let z = j + 719468.0;
    let ere = (z / 146097.0).floor();
    let ja = z - ere * 146097.0;
    let ya = ((ja - (ja / 1460.0).floor() + (ja / 36524.0).floor() - (ja / 146096.0).floor()) / 365.0).floor();
    let d = ja - (365.0 * ya + (ya / 4.0).floor() - (ya / 100.0).floor());
    let mp = ((5.0 * d + 2.0) / 153.0).floor();
    let jour = d - ((153.0 * mp + 2.0) / 5.0).floor() + 1.0;
    let m = (mp + 2.0) % 12.0;
    let y = ya + ere * 400.0 + if m < 2.0 { 1.0 } else { 0.0 };
    [y, m, jour, (j + 4.0).rem_euclid(7.0), (r / 3.6e6).floor(), (r / 6e4).floor() % 60.0, (r / 1e3).floor() % 60.0, r % 1e3]
}
fn composer(c: [f64; 7]) -> f64 {
    let c = c.map(f64::trunc);
    if c.iter().any(|x| !x.is_finite()) {
        return f64::NAN;
    }
    (jours(c[0], c[1]) + c[2] - 1.0) * JOUR + c[3] * 3.6e6 + c[4] * 6e4 + c[5] * 1e3 + c[6]
}
fn borner(t: f64) -> f64 {
    if t.abs() <= 8.64e15 { t.trunc() + 0.0 } else { f64::NAN }
}
/// Décalage local, en ms, à l'instant `t` (UTC).
fn decalage(t: f64) -> f64 {
    let s = (t / 1e3).floor() as libc::time_t;
    // SAFETY : `tm` n'a que des champs numériques et un pointeur que l'appel remplit.
    unsafe {
        let mut x: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&s, &mut x).is_null() { 0.0 } else { x.tm_gmtoff as f64 * 1e3 }
    }
}
fn vers_utc(t: f64) -> f64 {
    if t.is_nan() {
        return t;
    }
    let d = decalage(t - decalage(t));
    t - d
}
fn maintenant() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64)
}
fn valeur(m: &mut Vm, o: V) -> Result<f64, ()> {
    if m.t.est(o, k::OBJ) {
        if let Some(x) = m.propre(o, m.rac[rac::S_INTERNE]).and_then(|v| m.reel_de(v)) {
            return Ok(x);
        }
    }
    Err(m.erreur("TypeError: this is not a Date object."))
}
fn date_de(m: &mut Vm, o: V) -> Option<f64> {
    let p = m.t.est(o, k::OBJ).then(|| m.propre(o, m.rac[rac::S_INTERNE])).flatten()?;
    m.reel_de(p)
}
fn poser(m: &mut Vm, o: V, t: f64) -> V {
    let v = m.t.nombre(t);
    m.definir(o, m.rac[rac::S_INTERNE], v, CACHEE);
    v
}
fn args(m: &mut Vm, b: u32, n: u32) -> Result<f64, ()> {
    let mut c = [f64::NAN, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0];
    for i in 0..n.min(7) {
        c[i as usize] = m.num(m.pl(b + 1 + i))?;
    }
    if (0.0..100.0).contains(&c[0].trunc()) {
        c[0] = c[0].trunc() + 1900.0;
    }
    Ok(composer(c))
}
pub fn ctor(m: &mut Vm, b: u32, n: u32, neuf: bool) -> Res {
    if !neuf {
        m.horloge = true;
        let s = ecrire(maintenant(), 0);
        return Ok(m.t.texte(&s));
    }
    let t = if n == 0 {
        m.horloge = true;
        maintenant()
    } else if n == 1 {
        let v = m.pl(b + 1);
        if let Some(t) = date_de(m, v) {
            t
        } else {
            let v = m.primitif(v, 0)?;
            if m.t.est_texte(v) { let s = m.rust(v); analyser(&s) } else { m.num(v)? }
        }
    } else {
        vers_utc(args(m, b, n)?)
    };
    let f = m.forme_racine(m.rac[rac::P_DATE], 1);
    let o = m.objet_de(f);
    poser(m, o, borner(t));
    Ok(o)
}
pub fn now(m: &mut Vm, _: u32, _: u32, _: bool) -> Res {
    m.horloge = true;
    Ok(m.t.nombre(maintenant()))
}
pub fn parse(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let s = a(m, b, n, 0);
    let s = m.txt(s)?;
    let s = m.rust(s);
    Ok(m.t.nombre(borner(analyser(&s))))
}
pub fn utc(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let t = args(m, b, n)?;
    Ok(m.t.nombre(borner(t)))
}
/// N.date(d, rang, utc) ; rang −1 : la valeur, 8 : décalage en minutes.
pub fn champ(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (o, i, u) = (a(m, b, n, 0), a(m, b, n, 1), a(m, b, n, 2));
    let t = valeur(m, o)?;
    let i = val_ent(i);
    if i < 0 || t.is_nan() {
        return Ok(m.t.nombre(t));
    }
    let x = match i {
        8 => -decalage(t) / 6e4,
        _ => champs(if u == VRAI { t } else { t + decalage(t) })[i as usize],
    };
    Ok(m.t.nombre(x))
}
/// N.dateMettre(d, premier rang, utc, valeurs) ; rang −1 : la valeur entière.
pub fn mettre(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (o, i, u, l) = (a(m, b, n, 0), val_ent(a(m, b, n, 1)), a(m, b, n, 2), a(m, b, n, 3));
    let t = valeur(m, o)?;
    let mut v = vec![];
    for j in 0..m.t.l(l, 4) {
        v.push(m.num(m.el(l, j))?);
    }
    if i < 0 {
        return Ok(poser(m, o, borner(v.first().copied().unwrap_or(f64::NAN))));
    }
    // Date invalide : seule l'année la rétablit ; sinon rien n'est écrit.
    if t.is_nan() && i != 0 {
        return Ok(m.t.nombre(f64::NAN));
    }
    let t = if t.is_nan() { 0.0 } else { t };
    let c = champs(if u == VRAI { t } else { t + decalage(t) });
    // Le jour de la semaine ne se règle pas : les rangs suivants sont décalés d'un.
    let mut c = [c[0], c[1], c[2], c[4], c[5], c[6], c[7]];
    let d = if i > 3 { i - 1 } else { i } as usize;
    v.iter().enumerate().take(7 - d).for_each(|(j, x)| c[d + j] = *x);
    if v.is_empty() {
        c[d] = f64::NAN;
    }
    let t = composer(c);
    Ok(poser(m, o, borner(if u == VRAI { t } else { vers_utc(t) })))
}
/// 0 toString, 1 toDateString, 2 toTimeString, 3 ISO, 4 UTC, 5 locale, 6 date locale, 7 heure locale
fn ecrire(t: f64, g: i32) -> String {
    if t.is_nan() {
        return "Invalid Date".into();
    }
    let d = if matches!(g, 3 | 4) { 0.0 } else { decalage(t) };
    let [y, mo, j, s, h, mi, se, ms] = champs(t + d).map(|x| x as i64);
    let an = if y < 0 { format!("-{:04}", -y) } else { format!("{y:04}") };
    let jour = format!("{} {} {j:02} {an}", JOURS[s as usize], MOIS[mo as usize]);
    let (sg, dm) = (if d < 0.0 { '-' } else { '+' }, (d.abs() / 6e4) as i64);
    let heure = format!("{h:02}:{mi:02}:{se:02} GMT{sg}{:02}{:02} ({})", dm / 60, dm % 60, if d == 0.0 { "Coordinated Universal Time".to_string() } else { format!("GMT{sg}{:02}:{:02}", dm / 60, dm % 60) });
    let l1 = format!("{}/{j}/{y}", mo + 1);
    let l2 = format!("{}:{mi:02}:{se:02} {}", if h % 12 == 0 { 12 } else { h % 12 }, if h < 12 { "AM" } else { "PM" });
    match g {
        0 => format!("{jour} {heure}"),
        1 => jour,
        2 => heure,
        3 => format!("{}-{:02}-{j:02}T{h:02}:{mi:02}:{se:02}.{ms:03}Z", if (0..10000).contains(&y) { an } else { format!("{}{:06}", if y < 0 { '-' } else { '+' }, y.abs()) }, mo + 1),
        4 => format!("{}, {j:02} {} {an} {h:02}:{mi:02}:{se:02} GMT", JOURS[s as usize], MOIS[mo as usize]),
        5 => format!("{l1}, {l2}"),
        6 => l1,
        _ => l2,
    }
}
pub fn texte(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (o, g) = (a(m, b, n, 0), val_ent(a(m, b, n, 1)));
    let t = valeur(m, o)?;
    if g == 3 && t.is_nan() {
        return Err(m.erreur("RangeError: Invalid time value"));
    }
    Ok(m.t.texte(&ecrire(t, g)))
}
fn iso(s: &str) -> Option<f64> {
    let o = s.as_bytes();
    let nb = |d: usize, n: usize| s.get(d..d + n).filter(|x| x.bytes().all(|c| c.is_ascii_digit()))?.parse::<f64>().ok();
    let (mut y, mut i) = (nb(0, 4), 4);
    if y.is_none() && matches!(o.first(), Some(b'+' | b'-')) {
        y = nb(1, 6).map(|y| if o[0] == b'-' { -y } else { y });
        i = 7;
    }
    let mut c = [y?, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0];
    if o.get(i) == Some(&b'-') {
        c[1] = nb(i + 1, 2).filter(|x| (1.0..=12.0).contains(x))? - 1.0;
        i += 3;
        if o.get(i) == Some(&b'-') {
            c[2] = nb(i + 1, 2).filter(|x| (1.0..=31.0).contains(x))?;
            i += 3;
        }
    }
    if i == o.len() {
        return Some(composer(c));
    }
    if !matches!(o[i], b'T' | b't' | b' ') {
        return None;
    }
    c[3] = nb(i + 1, 2).filter(|&x| x <= 24.0)?;
    if o.get(i + 3) != Some(&b':') {
        return None;
    }
    c[4] = nb(i + 4, 2).filter(|&x| x < 60.0)?;
    i += 6;
    if o.get(i) == Some(&b':') {
        c[5] = nb(i + 1, 2).filter(|&x| x < 60.0)?;
        i += 3;
        if matches!(o.get(i), Some(b'.' | b',')) {
            let f = o[i + 1..].iter().take_while(|c| c.is_ascii_digit()).count();
            c[6] = (format!("0.{}", s.get(i + 1..i + 1 + f)?).parse::<f64>().ok()? * 1e3 + 1e-6).floor();
            i += 1 + f;
        }
    }
    let t = composer(c);
    match o.get(i) {
        None => Some(vers_utc(t)),
        Some(b'Z' | b'z') if i + 1 == o.len() => Some(t),
        Some(g @ (b'+' | b'-')) => {
            let h = nb(i + 1, 2)?;
            let mi = nb(i + 3 + (o.get(i + 3) == Some(&b':')) as usize, 2)?;
            let d = (h * 60.0 + mi) * 6e4;
            Some(if *g == b'-' { t + d } else { t - d })
        }
        _ => None,
    }
}
fn analyser(s: &str) -> f64 {
    let s = s.trim();
    // L'année zéro ne s'écrit pas avec un signe moins.
    if s.starts_with("-000000") {
        return f64::NAN;
    }
    if let Some(t) = iso(s) {
        return t;
    }
    // Formes libres : « Dec 29, 2026 10:00 GMT+0100 », « 12/29/2026 5:00 PM ».
    let (mut mois, mut nombres, mut heure, mut dec, mut midi) = (None, vec![], None, None, None);
    let o: Vec<char> = s.chars().collect();
    let mut i = 0;
    let mut prof = 0;
    while i < o.len() {
        let c = o[i];
        if c == '(' {
            prof += 1;
        } else if c == ')' {
            prof -= 1;
        }
        if prof > 0 || !c.is_ascii_alphanumeric() {
            if prof == 0 && matches!(c, '+' | '-') && heure.is_some() && o.get(i + 1).is_some_and(char::is_ascii_digit) {
                let x: String = o[i + 1..].iter().take_while(|c| c.is_ascii_digit() || **c == ':').collect();
                i += x.len() + 1;
                let x = x.replace(':', "");
                let x: f64 = x.parse().unwrap_or(0.0) * if x.len() <= 2 { 100.0 } else { 1.0 };
                let d = ((x / 100.0).floor() * 60.0 + x % 100.0) * 6e4;
                dec = Some(if c == '-' { -d } else { d });
                continue;
            }
            i += 1;
            continue;
        }
        let d = i;
        if c.is_ascii_digit() {
            while i < o.len() && (o[i].is_ascii_digit() || matches!(o[i], ':' | '.')) {
                i += 1;
            }
            let x: String = o[d..i].iter().collect();
            if x.contains(':') {
                let mut h = [0.0; 3];
                for (j, p) in x.split(':').take(3).enumerate() {
                    let Ok(p) = p.parse() else { return f64::NAN };
                    h[j] = p;
                }
                heure = Some(h);
            } else {
                let Ok(x) = x.trim_end_matches('.').parse::<f64>() else { return f64::NAN };
                nombres.push(x);
            }
            continue;
        }
        while i < o.len() && o[i].is_ascii_alphabetic() {
            i += 1;
        }
        let x: String = o[d..i].iter().collect::<String>().to_lowercase();
        match x.as_str() {
            "gmt" | "utc" | "z" | "ut" => dec = dec.or(Some(0.0)),
            "am" => midi = Some(false),
            "pm" => midi = Some(true),
            "t" | "at" | "of" | "th" | "st" | "nd" | "rd" => {}
            _ => {
                if let Some(p) = MOIS.iter().position(|q| x.starts_with(&q.to_lowercase())) {
                    mois = Some(p as f64);
                } else if !JOURS.iter().any(|q| x.starts_with(&q.to_lowercase())) {
                    return f64::NAN;
                }
            }
        }
    }
    let (y, mo, j) = match (mois, nombres.as_slice()) {
        (Some(m), [a, b, ..]) if *a > 31.0 => (*a, m, *b),
        (Some(m), [a, b, ..]) => (*b, m, *a),
        (Some(m), [a]) => (2001.0, m, *a),
        (None, [a, b, c, ..]) if *a > 31.0 => (*a, b - 1.0, *c),
        (None, [a, b, c, ..]) => (*c, a - 1.0, *b),
        _ => return f64::NAN,
    };
    let y = if y < 50.0 { y + 2000.0 } else if y < 100.0 { y + 1900.0 } else { y };
    let mut h = heure.unwrap_or([0.0; 3]);
    match midi {
        Some(true) if h[0] < 12.0 => h[0] += 12.0,
        Some(false) if h[0] == 12.0 => h[0] = 0.0,
        _ => {}
    }
    let t = composer([y, mo, j, h[0], h[1], h[2].floor(), 0.0]);
    match dec {
        Some(d) => t - d,
        None => vers_utc(t),
    }
}
