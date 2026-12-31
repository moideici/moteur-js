//! Modules : ce que `modules.js` demande au moteur. L'algorithme de la norme (liaison, évaluation, espaces
//! de noms, `import()`) est écrit là-bas et n'est compilé qu'au premier module.
//!
//! Une liaison est un couple `[contexte, rang]` : lire l'import, c'est lire la variable du module d'origine.
use crate::compile;
use crate::natif::{a, numero, vals_de};
use crate::tas::*;
use crate::vm::{rac, Res, Vm, CACHEE};
use std::path::{Path, PathBuf};

fn tableau(m: &mut Vm, l: &[V]) -> R {
    let t = m.tableau(l.len() as u32);
    for &v in l {
        m.pousser(t, v);
    }
    t
}
fn liste(m: &mut Vm, t: V) -> Vec<V> {
    (0..m.t.l(t, 4)).map(|i| m.el(t, i)).collect()
}
fn texte(m: &mut Vm, s: &str) -> V {
    m.t.texte(s)
}
fn texte_ou_nul(m: &mut Vm, s: Option<&str>) -> V {
    match s {
        Some(s) => m.t.texte(s),
        None => NUL,
    }
}
/// (adresse, texte) → [fonction, requêtes, imports, exports locaux, indirects, étoiles, attend]
pub fn compiler(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (u, s) = (a(m, b, n, 0), a(m, b, n, 1));
    let (u, s) = (m.rust(u), m.rust(s));
    let d = m.placer(&s);
    let (p, info) = compile::compiler_module(&s, &u, m, d).map_err(|e| m.erreur(&e))?;
    m.non_geres.extend(p.non_geres.iter().cloned());
    let f = m.installer(&p);
    let mut l = vec![];
    for (s, t, ph) in &info.requetes {
        let x = [texte(m, s), texte(m, t), ent(*ph as i32)];
        l.push(tableau(m, &x));
    }
    let requetes = tableau(m, &l);
    let mut l = vec![];
    for (q, nom) in &info.imports {
        let x = [ent(*q as i32), texte_ou_nul(m, nom.as_deref())];
        l.push(tableau(m, &x));
    }
    let imports = tableau(m, &l);
    let mut l = vec![];
    for (nom, r) in &info.locaux {
        let x = [texte(m, nom), ent(*r as i32)];
        l.push(tableau(m, &x));
    }
    let locaux = tableau(m, &l);
    let mut l = vec![];
    for (nom, q, la) in &info.indirects {
        let x = [texte(m, nom), ent(*q as i32), texte_ou_nul(m, la.as_deref())];
        l.push(tableau(m, &x));
    }
    let indirects = tableau(m, &l);
    let l: Vec<V> = info.etoiles.iter().map(|&q| ent(q as i32)).collect();
    let etoiles = tableau(m, &l);
    Ok(tableau(m, &[f, requetes, imports, locaux, indirects, etoiles, bool_v(info.attend)]))
}
/// (fermeture du corps, rang) → liaison vers cette variable du module.
pub fn case(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (f, r) = (a(m, b, n, 0), a(m, b, n, 1));
    let c = m.t.l(f, 4);
    Ok(tableau(m, &[c, r]))
}
/// Liaison qui ne dépend d'aucun code : espace de noms, export d'un module JSON.
pub fn cellule(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let c = m.t.neuf(k::CTX, 3);
    m.t.e(c, 1, 0);
    let v = a(m, b, n, 0);
    m.t.e(c, 2, v);
    Ok(tableau(m, &[c, ent(0)]))
}
/// (fermeture du corps, liaisons) : la table des imports du module.
pub fn liens(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (f, l) = (a(m, b, n, 0), a(m, b, n, 1));
    let mut t = vec![];
    for c in liste(m, l) {
        t.push(m.el(c, 0));
        t.push(m.el(c, 1));
    }
    let t = vals_de(m, &t);
    let c = m.t.l(f, 4);
    m.t.ev(c, 2, t);
    Ok(INDEF)
}
pub fn lire(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let c = a(m, b, n, 0);
    let (x, r) = (m.el(c, 0), m.el(c, 1));
    let v = m.t.l(x, 2 + val_ent(r) as usize);
    if v == TROU {
        return Err(m.erreur("ReferenceError: Cannot access variable before initialization"));
    }
    Ok(v)
}
/// (fermeture du corps, rang, valeur) : `import.meta`.
pub fn ecrire(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (f, r, v) = (a(m, b, n, 0), a(m, b, n, 1), a(m, b, n, 2));
    let c = m.t.l(f, 4);
    m.t.ev(c, 2 + val_ent(r) as usize, v);
    Ok(INDEF)
}
/// `then` d'une promesse du moteur, que la page ne peut pas détourner.
pub fn puis(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let p = a(m, b, n, 0);
    let f = [a(m, b, n, 1), a(m, b, n, 2)];
    m.puis(p, f[0], f[1])
}
/// Chemin sans `.` ni `..`.
fn net(p: &Path) -> PathBuf {
    let mut o = PathBuf::new();
    for c in p.components() {
        match c {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                o.pop();
            }
            c => o.push(c),
        }
    }
    o
}
/// (référent, spécificateur) → chemin, pour le lanceur ; `undefined` hors de lui.
pub fn disque(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (r, s) = (a(m, b, n, 0), a(m, b, n, 1));
    let (mut r, s) = (m.rust(r), m.rust(s));
    let Some(base) = &m.disque else { return Ok(INDEF) };
    if r.is_empty() {
        r = base.clone();
    }
    if !(s.starts_with("./") || s.starts_with("../") || s.starts_with('/')) {
        return Ok(INDEF);
    }
    let p = net(&Path::new(&r).parent().unwrap_or(Path::new(".")).join(s));
    Ok(m.t.texte(&p.to_string_lossy()))
}
pub fn fichier(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (p, octets) = (a(m, b, n, 0), a(m, b, n, 1) == VRAI);
    let p = m.rust(p);
    // Des octets bruts : un caractère par octet.
    let lire = |p| if octets { std::fs::read(p).ok().map(|o| o.into_iter().map(char::from).collect()) } else { std::fs::read_to_string(p).ok() };
    match m.disque.is_some().then(|| lire(p)).flatten() {
        Some(s) => Ok(m.t.texte(&s)),
        None => Ok(INDEF),
    }
}
/// `import(spécificateur, options)` écrit par la page ; le référent est glissé par le compilateur.
pub fn importer(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let x = [a(m, b, n, 0), a(m, b, n, 1), a(m, b, n, 2), a(m, b, n, 3)];
    let o = m.modules()?;
    let f = m.lire_nom(o, "importer")?;
    m.appeler(f, o, &x)
}

impl Vm {
    /// L'objet de `modules.js`, compilé à la première demande.
    pub fn modules(&mut self) -> Res {
        if self.rac[rac::MODULES] != 0 {
            return Ok(self.rac[rac::MODULES]);
        }
        let o = self.objet();
        for (nom, id) in [("compiler", "modCompiler"), ("case", "modCase"), ("cellule", "modCellule"), ("liens", "modLiens"), ("lire", "modLire"), ("ecrire", "modEcrire"), ("puis", "modPuis"), ("disque", "modDisque"), ("fichier", "modFichier"), ("promesse", "promesse")] {
            let f = self.fonction_native(numero(id));
            let c = self.nom(nom);
            self.definir(o, c, f, CACHEE);
        }
        let f = self.evaluer(include_str!("modules.js"))?;
        let g = self.rac[rac::GLOBJ];
        let r = self.appeler(f, g, &[o])?;
        self.rac[rac::MODULES] = r;
        let h = self.rac[rac::MODULES_HOTE];
        if h != 0 {
            let poser = self.lire_nom(r, "hote")?;
            self.appeler(poser, r, &[h])?;
        }
        Ok(r)
    }
    /// Charge, lie et évalue le module à cette adresse ; rend la promesse de son évaluation.
    pub fn executer_module(&mut self, adresse: &str) -> Result<V, String> {
        let r = self.modules().and_then(|o| {
            let f = self.lire_nom(o, "executer")?;
            let u = self.t.texte(adresse);
            self.appeler_sommet(f, o, &[u]).map_err(|e| self.rac[rac::LEVE] = e)
        });
        r.map_err(|()| {
            let e = std::mem::replace(&mut self.rac[rac::LEVE], 0);
            self.decrire(e)
        })
    }
}
