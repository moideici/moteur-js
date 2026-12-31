//! Image : tout l'état du moteur dans un fichier, repris ailleurs par simple projection.
//!
//! `[magie 8][contrôle 32][longueur de l'en-tête 8][en-tête][bourrage à 4096][ancienne génération]`
//! Le contrôle BLAKE3 couvre l'en-tête et le tas : un fichier abîmé est refusé.
use crate::tas::*;
use crate::vm::{rac, Vm};
use std::io::Write;
use std::path::Path;

const MAGIE: &[u8; 8] = b"MJS0004\n";

/// Octets d'une image : en-tête aligné, et tas.
fn entete(m: &mut Vm) -> Vec<u8> {
    assert!(m.cadres.is_empty(), "sauvegarde pendant une exécution");
    m.ramasser(true);
    let mut e: Vec<u8> = vec![];
    let (d, h) = m.t.zone();
    for v in [d, h, m.t.atomes, m.t.n_atomes, m.t.epoque, m.sources, m.rac.len() as u32] {
        e.extend(v.to_le_bytes());
    }
    m.rac.iter().for_each(|v| e.extend(v.to_le_bytes()));
    e.extend((m.noms.len() as u32).to_le_bytes());
    for n in &m.noms {
        e.extend((n.len() as u32).to_le_bytes());
        e.extend(n.as_bytes());
    }
    let mut b = blake3::Hasher::new();
    b.update(&e);
    b.update(m.t.vivants());
    let mut o = vec![];
    o.extend(MAGIE);
    o.extend(b.finalize().as_bytes());
    o.extend((e.len() as u64).to_le_bytes());
    o.extend(e);
    o.resize(o.len().next_multiple_of(4096), 0);
    o
}
pub fn sauver(m: &mut Vm, f: &Path) -> std::io::Result<usize> {
    // Des tampons partagés vivent hors du tas : l'image ne les contiendrait pas.
    if m.fils.as_ref().is_some_and(|f| !f.blocs.is_empty()) {
        return Err(std::io::Error::other("mémoire partagée entre fils"));
    }
    let o = entete(m);
    let tmp = f.with_extension(format!("{}.tmp", std::process::id()));
    let mut s = std::fs::File::create(&tmp)?;
    s.write_all(&o)?;
    s.write_all(m.t.vivants())?;
    drop(s);
    std::fs::rename(&tmp, f)?;
    Ok(o.len() + m.t.vivants().len())
}
/// Image en mémoire, à embarquer dans un programme (voir [`charger_integree`]).
pub fn octets(m: &mut Vm) -> Vec<u8> {
    let mut o = entete(m);
    o.extend(m.t.vivants());
    // Pages entières : rien d'autre ne doit se trouver derrière le tas une fois projeté.
    o.resize(o.len().next_multiple_of(4096), 0);
    o
}
/// Contrôle BLAKE3 d'une image, qui l'identifie.
pub fn empreinte(f: &Path) -> Option<[u8; 32]> {
    use std::os::unix::fs::FileExt;
    let mut t = [0u8; 32];
    std::fs::File::open(f).ok()?.read_exact_at(&mut t, 8).ok()?;
    Some(t)
}
/// `None` : absente, abîmée ou d'un autre format.
pub fn charger(f: &Path) -> Option<Vm> {
    let s = std::fs::File::open(f).ok()?;
    let n = s.metadata().ok()?.len();
    let mut t = [0u8; 48];
    use std::os::unix::fs::FileExt;
    s.read_exact_at(&mut t, 0).ok()?;
    if &t[..8] != MAGIE {
        return None;
    }
    let ne = u64::from_le_bytes(t[40..48].try_into().unwrap());
    if ne > 64 << 20 || 48 + ne > n {
        return None;
    }
    let mut e = vec![0u8; ne as usize];
    s.read_exact_at(&mut e, 48).ok()?;
    let m = monter(&e, |t, d, h| {
        let de = (48 + ne).next_multiple_of(4096);
        h >= d && de + (h - d) as u64 == n && t.projeter(&s, de, d, h)
    })?;
    let mut b = blake3::Hasher::new();
    b.update(&e);
    b.update(m.t.vivants());
    (b.finalize().as_bytes()[..] == t[8..40]).then_some(m)
}
/// Image embarquée dans le programme : jamais vérifiée, projetée depuis l'exécutable si elle y est
/// alignée (ses pages intactes sont alors partagées), sinon copiée.
pub fn charger_integree(b: &'static [u8]) -> Option<Vm> {
    if b.get(..8)? != MAGIE {
        return None;
    }
    let ne = u64::from_le_bytes(b[40..48].try_into().unwrap()) as usize;
    let z = &b[(48 + ne).next_multiple_of(4096)..];
    monter(&b[48..48 + ne], |t, d, h| {
        let Some(z) = z.get(..(h - d) as usize) else { return false };
        if let Some((f, de)) = dans_executable(z) {
            if t.projeter(&f, de, d, h) {
                return true;
            }
        }
        t.copier(z, d);
        true
    })
}
/// Fichier et décalage d'où vient une zone constante du programme.
fn dans_executable(z: &'static [u8]) -> Option<(std::fs::File, u64)> {
    let a = z.as_ptr() as u64;
    if a % 4096 != 0 {
        return None;
    }
    for l in std::fs::read_to_string("/proc/self/maps").ok()?.lines() {
        let mut c = l.split_ascii_whitespace();
        let (x, y) = c.next()?.split_once('-')?;
        let (x, y) = (u64::from_str_radix(x, 16).ok()?, u64::from_str_radix(y, 16).ok()?);
        if a >= x && a + z.len() as u64 <= y {
            let de = u64::from_str_radix(c.nth(1)?, 16).ok()? + (a - x);
            // Un fichier remplacé depuis le lancement n'a plus rien à voir.
            let f = std::fs::File::open("/proc/self/exe").ok()?;
            use std::os::unix::fs::MetadataExt;
            let ino: u64 = c.nth(1)?.parse().ok()?;
            return (f.metadata().ok()?.ino() == ino && de % 4096 == 0).then_some((f, de));
        }
    }
    None
}
fn monter(e: &[u8], poser: impl FnOnce(&mut Tas, u32, u32) -> bool) -> Option<Vm> {
    let mut p = 0;
    let mut u = || {
        let v = e.get(p..p + 4)?;
        p += 4;
        Some(u32::from_le_bytes(v.try_into().unwrap()))
    };
    let [d, h, atomes, n_atomes, epoque, sources, nr] = [u()?, u()?, u()?, u()?, u()?, u()?, u()?];
    if nr as usize != rac::N {
        return None;
    }
    let racines: Vec<V> = (0..nr).map(|_| u()).collect::<Option<_>>()?;
    let nn = u()?;
    let mut noms = vec![];
    let mut q = p;
    for _ in 0..nn {
        let l = u32::from_le_bytes(e.get(q..q + 4)?.try_into().unwrap()) as usize;
        noms.push(String::from_utf8(e.get(q + 4..q + 4 + l)?.to_vec()).ok()?);
        q += 4 + l;
    }
    let mut m = Vm::nue();
    if !poser(&mut m.t, d, h) {
        return None;
    }
    m.t.atomes = atomes;
    m.t.n_atomes = n_atomes;
    m.t.epoque = epoque;
    m.sources = sources;
    m.rac = racines;
    m.rebrancher(noms);
    Some(m)
}
