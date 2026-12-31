//! Code compilé des gros scripts, gardé sur disque : une bibliothèque commune à plusieurs pages n'est
//! analysée qu'une fois.
//!
//! `[magie 8][BLAKE3 du reste 32][globales][noms][fonctions]`. Le nom du fichier vient du texte du script
//! et de l'empreinte du programme. Les numéros de globales, propres à chaque moteur, sont refaits à la lecture.
use crate::code::*;
use crate::compile::Globales;
use std::path::PathBuf;

const MAGIE: &[u8; 8] = b"MJC0001\n";
/// En deçà (octets), relire coûterait autant que compiler.
pub const SEUIL: usize = 16 << 10;

pub struct Depot {
    pub dossier: PathBuf,
    /// Change avec le programme : ses instructions ne valent que pour lui.
    pub empreinte: [u8; 32],
    /// Taille de script (octets) à partir de laquelle son code est gardé.
    pub seuil: usize,
    pub a_ecrire: Vec<(PathBuf, Vec<u8>)>,
}
impl Depot {
    pub fn chemin(&self, src: &str) -> PathBuf {
        let h = blake3::Hasher::new().update(&self.empreinte).update(src.as_bytes()).finalize();
        self.dossier.join(format!("{}.code", h.to_hex()))
    }
    /// Écrit ce qui attend, à un moment calme. Un échec est sans conséquence.
    pub fn ecrire(&mut self) {
        for (f, b) in self.a_ecrire.drain(..) {
            let tmp = f.with_extension(format!("{}.tmp", std::process::id()));
            if std::fs::create_dir_all(&self.dossier).and_then(|_| std::fs::write(&tmp, b)).and_then(|_| std::fs::rename(&tmp, &f)).is_err() {
                std::fs::remove_file(&tmp).ok();
            }
        }
    }
}
fn globale(x: u64) -> bool {
    [Op::LireGlobal, Op::EcrireGlobal, Op::TypeDeGlobal, Op::VerifGlobal, Op::GlobalVar].iter().any(|&o| x as u16 == o as u16)
}

fn e32(o: &mut Vec<u8>, x: usize) {
    o.extend((x as u32).to_le_bytes())
}
fn etxt(o: &mut Vec<u8>, s: &str) {
    e32(o, s.len());
    o.extend(s.as_bytes())
}
/// `noms` : globales du moteur ; `decalage` : celui de la compilation.
pub fn encoder(p: &Programme, noms: &[String], decalage: u32) -> Option<Vec<u8>> {
    if !p.non_geres.is_empty() {
        return None;
    }
    let mut g: Vec<u32> = p.fonctions.iter().flat_map(|f| f.ins.iter().filter(|&&x| globale(x)).map(|x| (x >> 32) as u32)).collect();
    g.sort_unstable();
    g.dedup();
    let mut o = vec![0; 40];
    e32(&mut o, g.len());
    g.iter().for_each(|&i| etxt(&mut o, &noms[i as usize]));
    e32(&mut o, p.noms.len());
    p.noms.iter().for_each(|s| etxt(&mut o, s));
    e32(&mut o, p.fonctions.len());
    for f in &p.fonctions {
        e32(&mut o, f.ins.len());
        for &x in &f.ins {
            let x = if globale(x) { x & 0xffff_ffff | (g.binary_search(&((x >> 32) as u32)).unwrap() as u64) << 32 } else { x };
            o.extend(x.to_le_bytes());
        }
        e32(&mut o, f.caches.len());
        f.caches.iter().for_each(|&x| e32(&mut o, x as usize));
        for x in [f.registres as u32 | (f.params as u32) << 16, f.longueur as u32, f.drapeaux, f.source.0 - decalage, f.source.1 - decalage] {
            e32(&mut o, x as usize);
        }
        etxt(&mut o, &f.nom);
        e32(&mut o, f.consts.len());
        for c in &f.consts {
            match c {
                Constante::Texte(s) => {
                    o.push(0);
                    etxt(&mut o, s)
                }
                Constante::Texte16(u) => {
                    o.push(1);
                    e32(&mut o, u.len());
                    u.iter().for_each(|x| o.extend(x.to_le_bytes()))
                }
                Constante::Gabarit(l, b) => {
                    o.push(2);
                    e32(&mut o, l.len());
                    for (l, b) in l.iter().zip(b) {
                        o.push(l.is_some() as u8);
                        etxt(&mut o, l.as_deref().unwrap_or(""));
                        etxt(&mut o, b);
                    }
                }
                Constante::Reel(x) => {
                    o.push(3);
                    o.extend(x.to_le_bytes())
                }
                Constante::Grand(s) => {
                    o.push(5);
                    etxt(&mut o, s)
                }
                Constante::Fonction(n) => {
                    o.push(4);
                    e32(&mut o, *n)
                }
            }
        }
    }
    let h = *blake3::hash(&o[40..]).as_bytes();
    o[..8].copy_from_slice(MAGIE);
    o[8..40].copy_from_slice(&h);
    Some(o)
}

struct Lecteur<'a>(&'a [u8]);
impl<'a> Lecteur<'a> {
    fn octets(&mut self, n: usize) -> Option<&'a [u8]> {
        let (a, b) = self.0.split_at_checked(n)?;
        self.0 = b;
        Some(a)
    }
    fn u8(&mut self) -> Option<u8> {
        self.octets(1).map(|x| x[0])
    }
    fn u32(&mut self) -> Option<u32> {
        self.octets(4).map(|x| u32::from_le_bytes(x.try_into().unwrap()))
    }
    fn u64(&mut self) -> Option<u64> {
        self.octets(8).map(|x| u64::from_le_bytes(x.try_into().unwrap()))
    }
    fn txt(&mut self) -> Option<&'a str> {
        let n = self.u32()? as usize;
        std::str::from_utf8(self.octets(n)?).ok()
    }
}
pub fn decoder(b: &[u8], m: &mut dyn Globales, decalage: u32) -> Option<Programme> {
    if b.get(..8)? != MAGIE || blake3::hash(b.get(40..)?).as_bytes()[..] != b[8..40] {
        return None;
    }
    let l = &mut Lecteur(&b[40..]);
    let mut g = vec![];
    for _ in 0..l.u32()? {
        g.push(m.index(l.txt()?));
    }
    // Un nom privé n'appartient qu'à son script.
    let nom = |s: &str| if s.starts_with("\0#") { format!("{s}+{decalage}") } else { s.to_string() };
    let mut noms = vec![];
    for _ in 0..l.u32()? {
        noms.push(nom(l.txt()?));
    }
    let mut fonctions = vec![];
    for _ in 0..l.u32()? {
        let n = l.u32()? as usize;
        let mut ins: Vec<u64> = l.octets(n * 8)?.chunks_exact(8).map(|x| u64::from_le_bytes(x.try_into().unwrap())).collect();
        for x in &mut ins {
            if globale(*x) {
                *x = *x & 0xffff_ffff | (*g.get((*x >> 32) as usize)? as u64) << 32;
            }
        }
        let n = l.u32()? as usize;
        let caches = l.octets(n * 4)?.chunks_exact(4).map(|x| u32::from_le_bytes(x.try_into().unwrap())).collect();
        let [rp, lo, drapeaux, s0, s1] = [l.u32()?, l.u32()?, l.u32()?, l.u32()?, l.u32()?];
        let nom_f = l.txt()?.to_string();
        let mut consts = vec![];
        for _ in 0..l.u32()? {
            consts.push(match l.u8()? {
                0 => Constante::Texte(nom(l.txt()?)),
                1 => {
                    let n = l.u32()? as usize;
                    Constante::Texte16(l.octets(n * 2)?.chunks_exact(2).map(|x| u16::from_le_bytes(x.try_into().unwrap())).collect())
                }
                2 => {
                    let (mut x, mut y) = (vec![], vec![]);
                    for _ in 0..l.u32()? {
                        let v = l.u8()? != 0;
                        let s = l.txt()?;
                        x.push(v.then(|| s.to_string()));
                        y.push(l.txt()?.to_string());
                    }
                    Constante::Gabarit(x, y)
                }
                3 => Constante::Reel(l.u64()?),
                4 => Constante::Fonction(l.u32()? as usize),
                5 => Constante::Grand(l.txt()?.to_string()),
                _ => return None,
            });
        }
        fonctions.push(Fonction { ins, consts, caches, registres: rp as u16, params: (rp >> 16) as u16, longueur: lo as u16, drapeaux, nom: nom_f, source: (s0 + decalage, s1 + decalage) });
    }
    Some(Programme { fonctions, noms, non_geres: vec![], declare: vec![] })
}
