//! Fuseaux horaires, lus dans la base du système (TZif), et données de langue compressées.
use rustc_hash::FxHashMap;

const DOSSIERS: [&str; 3] = ["/usr/share/zoneinfo", "/usr/lib/zoneinfo", "/var/db/timezone/zoneinfo"];
static LANGUES: &[u8] = include_bytes!("intl.bin");

/// Données d'une langue (« » : les listes communes).
pub fn langue(k: &str) -> String {
    let mut i = 0;
    while i + 12 <= LANGUES.len() {
        let n = u32::from_le_bytes(LANGUES[i..i + 4].try_into().unwrap()) as usize;
        let nom = &LANGUES[i + 4..i + 12];
        if nom.iter().position(|c| *c == 0).map_or(nom, |f| &nom[..f]) == k.as_bytes() {
            let mut s = String::new();
            let _ = std::io::Read::read_to_string(&mut flate2::read::DeflateDecoder::new(&LANGUES[i + 12..i + 12 + n]), &mut s);
            return s;
        }
        i += 12 + n;
    }
    String::new()
}

#[derive(Default)]
pub struct Zone {
    /// (instant, décalage, été)
    l: Vec<(i64, i32, bool)>,
    avant: (i32, bool),
    regle: Option<Regle>,
}
struct Regle {
    hiver: i32,
    ete: Option<(i32, Date, Date)>,
}
/// Jour d'une règle POSIX (`Mm.s.j/h`, `Jn`, `n`) et secondes depuis minuit.
enum Quand {
    Mois(i64, i64, i64),
    Sans29(i64),
    Jour(i64),
}
type Date = (Quand, i64);

/// Jours depuis 1970 du 1er du mois.
fn jour1(a: i64, m: i64) -> i64 {
    let (a, m) = if m <= 2 { (a - 1, m + 9) } else { (a, m - 3) };
    let e = a.div_euclid(400);
    let r = a - e * 400;
    e * 146097 + r * 365 + r / 4 - r / 100 + (153 * m + 2) / 5 - 719468
}
fn quand(a: i64, d: &Date) -> i64 {
    let j = match d.0 {
        Quand::Mois(m, s, w) => {
            let p = jour1(a, m);
            let mut j = p + (w - (p + 4).rem_euclid(7)).rem_euclid(7) + (s - 1) * 7;
            let fin = if m == 12 { jour1(a + 1, 1) } else { jour1(a, m + 1) };
            while j >= fin {
                j -= 7;
            }
            j
        }
        Quand::Sans29(n) => jour1(a, 1) + n - 1 + (n >= 60 && jour1(a, 3) - jour1(a, 2) == 29) as i64,
        Quand::Jour(n) => jour1(a, 1) + n,
    };
    j * 86400 + d.1
}
impl Regle {
    fn lire(s: &str) -> Option<Regle> {
        let mut c = s;
        nom(&mut c)?;
        let hiver = -heure(&mut c)?;
        if c.is_empty() {
            return Some(Regle { hiver: hiver as i32, ete: None });
        }
        nom(&mut c)?;
        let ete = if c.starts_with(',') { hiver + 3600 } else { -heure(&mut c)? };
        let mut l = c.strip_prefix(',')?.split(',').map(|x| {
            let (d, h) = x.split_once('/').unwrap_or((x, "2"));
            let q = if let Some(m) = d.strip_prefix('M') {
                let v: Vec<i64> = m.split('.').filter_map(|x| x.parse().ok()).collect();
                Quand::Mois(*v.first()?, *v.get(1)?, *v.get(2)?)
            } else if let Some(j) = d.strip_prefix('J') {
                Quand::Sans29(j.parse().ok()?)
            } else {
                Quand::Jour(d.parse().ok()?)
            };
            Some((q, heure(&mut { h })?))
        });
        Some(Regle { hiver: hiver as i32, ete: Some((ete as i32, l.next()??, l.next()??)) })
    }
    fn a(&self, t: i64) -> (i32, bool) {
        let Some((d, debut, fin)) = &self.ete else { return (self.hiver, false) };
        let an = {
            let j = (t + self.hiver as i64).div_euclid(86400);
            let mut a = 1970 + j.div_euclid(366);
            while jour1(a + 1, 1) <= j {
                a += 1;
            }
            a
        };
        let (x, y) = (quand(an, debut) - self.hiver as i64, quand(an, fin) - *d as i64);
        let ete = if x < y { t >= x && t < y } else { t >= x || t < y };
        if ete { (*d, true) } else { (self.hiver, false) }
    }
}
fn nom(c: &mut &str) -> Option<()> {
    let n = if c.starts_with('<') { c.find('>')? + 1 } else { c.find(|x: char| !x.is_ascii_alphabetic()).unwrap_or(c.len()) };
    *c = &c[n..];
    (n > 0).then_some(())
}
fn heure(c: &mut &str) -> Option<i64> {
    let n = c.find(|x: char| !(x.is_ascii_digit() || matches!(x, '+' | '-' | ':'))).unwrap_or(c.len());
    let (s, r) = c.split_at(n);
    *c = r;
    let neg = s.starts_with('-');
    let mut v = 0;
    for (x, k) in s.trim_start_matches(['+', '-']).split(':').zip([3600, 60, 1]) {
        v += x.parse::<i64>().ok()? * k;
    }
    Some(if neg { -v } else { v })
}

impl Zone {
    fn lire(b: &[u8]) -> Option<Zone> {
        let n = |b: &[u8], i: usize| Some(i32::from_be_bytes(b.get(i..i + 4)?.try_into().ok()?) as i64);
        if b.get(..4)? != b"TZif" || b[4] < b'2' {
            return None;
        }
        let t = |i: usize| -> Option<[usize; 6]> {
            let mut r = [0; 6];
            for (k, x) in r.iter_mut().enumerate() {
                *x = n(b, i + 20 + k * 4)? as usize;
            }
            Some(r)
        };
        // Le premier bloc (dates sur 32 bits) est sauté.
        let [ut, std, saut, temps, types, noms] = t(0)?;
        let d = 44 + temps * 5 + types * 6 + noms + saut * 8 + std + ut;
        let [ut, std, saut, temps, types, noms] = t(d)?;
        let (d, e) = (d + 44, d + 44 + temps * 9);
        let typ = |k: usize| Some((n(b, e + k * 6)? as i32, *b.get(e + k * 6 + 4)? != 0));
        let mut z = Zone { avant: typ(0)?, ..Default::default() };
        for i in 0..temps {
            let (o, x) = typ(*b.get(d + temps * 8 + i)? as usize)?;
            z.l.push((i64::from_be_bytes(b.get(d + i * 8..d + i * 8 + 8)?.try_into().ok()?), o, x));
        }
        let f = e + types * 6 + noms + saut * 12 + std + ut;
        z.regle = Regle::lire(std::str::from_utf8(b.get(f..)?).ok()?.trim());
        Some(z)
    }
    fn a(&self, t: i64) -> (i32, bool) {
        let i = self.l.partition_point(|x| x.0 <= t);
        if i == self.l.len() {
            if let Some(r) = &self.regle {
                return r.a(t);
            }
        }
        if i == 0 { self.avant } else { (self.l[i - 1].1, self.l[i - 1].2) }
    }
}

thread_local!(static ZONES: std::cell::RefCell<FxHashMap<String, Option<Zone>>> = Default::default());

/// Décalage en secondes d'une zone à un instant, `+ 0,5` en heure d'été ; NaN : zone inconnue.
pub fn decalage(nom: &str, t: f64) -> f64 {
    if matches!(nom, "UTC" | "Etc/UTC" | "GMT" | "Etc/GMT") {
        return 0.0;
    }
    if nom.split('/').any(|x| x.is_empty() || !x.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-' | b'+'))) {
        return f64::NAN;
    }
    ZONES.with_borrow_mut(|z| {
        let z = z.entry(nom.into()).or_insert_with(|| DOSSIERS.iter().find_map(|d| Zone::lire(&std::fs::read(format!("{d}/{nom}")).ok()?)));
        z.as_ref().map_or(f64::NAN, |z| {
            let (o, e) = z.a(t.floor() as i64);
            o as f64 + if e { 0.5 } else { 0.0 }
        })
    })
}

/// Nom de la zone du système.
pub fn ici() -> String {
    let propre = |s: &str| DOSSIERS.iter().find_map(|d| s.split_once(&format!("{d}/")).map(|x| x.1.to_string())).unwrap_or_else(|| s.to_string());
    let v = std::env::var("TZ").ok().map(|s| propre(s.trim_start_matches(':'))).filter(|s| !s.is_empty());
    let v = v.or_else(|| std::fs::canonicalize("/etc/localtime").ok().map(|p| propre(&p.to_string_lossy()))).filter(|s| !s.starts_with('/'));
    match v.as_deref() {
        None | Some("Etc/UTC" | "Etc/UCT" | "UCT" | "Zulu" | "Etc/Zulu" | "Universal" | "Etc/Universal") => "UTC".into(),
        Some(s) => s.into(),
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    #[test]
    fn zones() {
        if !std::path::Path::new(DOSSIERS[0]).join("Europe/Paris").exists() {
            return;
        }
        // 15 janvier et 15 juillet 2026, puis 2050 (règle POSIX), puis 1950.
        assert_eq!(decalage("Europe/Paris", 1768478400.0), 3600.0);
        assert_eq!(decalage("Europe/Paris", 1784116800.0), 7200.5);
        assert_eq!(decalage("Europe/Paris", 2541412800.0), 7200.5);
        assert_eq!(decalage("Australia/Sydney", 2525083200.0), 39600.5);
        assert_eq!(decalage("Asia/Kolkata", 0.0), 19800.0);
        assert_eq!(decalage("Europe/Paris", -631152000.0), 3600.0);
        assert!(decalage("../../etc/passwd", 0.0).is_nan());
        assert!(langue("fr").contains("janvier"));
    }
}
