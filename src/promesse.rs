//! Promesses et file des microtâches.
//!
//! État interne d'une promesse : VALS [état, valeur, réactions, suivie]. État : 0 en attente, 1 tenue, 2 rejetée.
//! Réaction : VALS [genre, sur succès, sur échec, promesse dérivée] ; genre 0 : `then`, 1 : fonction asynchrone.
//! Tâche : VALS [genre, fonction, valeur, dérivée, état] ; 2 : adopter un objet à `then`, 3 : `queueMicrotask`.
use crate::natif::{a, vals_de, numero};
use crate::tas::*;
use crate::vm::{rac, Res, Vm, CACHEE};

pub fn neuve(m: &mut Vm) -> R {
    let f = m.forme_racine(m.rac[rac::P_PROMESSE], 1);
    let p = m.objet_de(f);
    let c = vals_de(m, &[ent(0), INDEF, 0, FAUX]);
    m.definir(p, m.rac[rac::S_INTERNE], c, CACHEE);
    p
}
fn cellule(m: &mut Vm, p: V) -> Option<R> {
    if !m.t.est(p, k::OBJ) {
        return None;
    }
    m.propre(p, m.rac[rac::S_INTERNE]).filter(|&c| m.t.est(c, k::VALS) && m.t.l(c, 1) == 4 && matches!(m.t.l(c, 5), VRAI | FAUX))
}
/// (état, valeur) d'une promesse, pour l'hôte.
pub fn etat(m: &mut Vm, p: V) -> Option<(i32, V, bool)> {
    let c = cellule(m, p)?;
    Some((val_ent(m.t.l(c, 2)), m.t.l(c, 3), m.t.l(c, 5) == VRAI))
}
fn tache(m: &mut Vm, l: &[V]) {
    let t = vals_de(m, l);
    let f = m.rac[rac::TACHES];
    m.pousser(f, t);
}
pub fn regler(m: &mut Vm, p: V, etat: i32, v: V) {
    let Some(c) = cellule(m, p) else { return };
    if m.t.l(c, 2) != ent(0) {
        return;
    }
    let r = m.t.l(c, 4);
    m.t.e(c, 2, ent(etat));
    m.t.ev(c, 3, v);
    m.t.e(c, 4, 0);
    if etat == 2 && m.t.l(c, 5) == FAUX {
        let l = m.rac[rac::REJETS];
        m.pousser(l, p);
    }
    if r != 0 {
        for i in 0..m.t.l(r, 4) {
            let x = m.el(r, i);
            reagir(m, x, etat, v);
        }
    }
}
fn reagir(m: &mut Vm, x: R, etat: i32, v: V) {
    let f = m.t.l(x, if etat == 1 { 3 } else { 4 });
    let (g, d) = (m.t.l(x, 2), m.t.l(x, 5));
    tache(m, &[g, f, v, d, ent(etat)]);
}
fn suivre(m: &mut Vm, p: V, x: R) {
    let c = cellule(m, p).unwrap();
    m.t.e(c, 5, VRAI);
    let e = val_ent(m.t.l(c, 2));
    if e != 0 {
        return reagir(m, x, e, m.t.l(c, 3));
    }
    let mut r = m.t.l(c, 4);
    if r == 0 {
        r = m.tableau(1);
        m.t.ev(c, 4, r);
    }
    m.pousser(r, x);
}
/// Fonction `resolve` : adopte un objet qui a `then`.
pub fn resoudre(m: &mut Vm, p: V, v: V) {
    if v == p {
        m.erreur("TypeError: Chaining cycle detected for promise #<Promise>");
        let e = std::mem::replace(&mut m.rac[rac::LEVE], 0);
        return regler(m, p, 2, e);
    }
    if !m.t.est_objet(v) {
        return regler(m, p, 1, v);
    }
    match m.lire(v, m.rac[rac::A_THEN]) {
        Ok(f) if m.appelable(f) => tache(m, &[ent(2), f, v, p, ent(0)]),
        Ok(_) => regler(m, p, 1, v),
        Err(()) => {
            let e = std::mem::replace(&mut m.rac[rac::LEVE], 0);
            regler(m, p, 2, e)
        }
    }
}
/// `Promise.resolve`, et ce qu'attend `await`.
pub fn de(m: &mut Vm, v: V) -> Res {
    if cellule(m, v).is_some() {
        return Ok(v);
    }
    let p = neuve(m);
    resoudre(m, p, v);
    Ok(p)
}
/// La fonction asynchrone d'état `x` reprendra quand `p` sera réglée.
pub fn enchainer_gen(m: &mut Vm, p: V, x: R) {
    let r = vals_de(m, &[ent(1), INDEF, INDEF, x]);
    suivre(m, p, r);
}
impl Vm {
    /// `p.then(f, g)` sans passer par la page ; `p`, s'il n'est pas une promesse, est d'abord adopté.
    pub fn puis(&mut self, p: V, f: V, g: V) -> Res {
        let p = de(self, p)?;
        let d = neuve(self);
        let r = vals_de(self, &[ent(0), f, g, d]);
        suivre(self, p, r);
        Ok(d)
    }
}
pub fn then(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let p = m.pl(b);
    if cellule(m, p).is_none() {
        return Err(m.erreur("TypeError: Method Promise.prototype.then called on incompatible receiver"));
    }
    // Une autre classe (`constructor`, `Symbol.species`) fabrique la promesse rendue : voir `base.js`.
    let c = m.lire(p, m.rac[rac::A_CONSTRUCTOR])?;
    if c != m.rac[rac::F_PROMESSE] {
        let (x, y) = (a(m, b, n, 0), a(m, b, n, 1));
        let aide = m.rac[rac::PUIS_ESPECE];
        return m.appeler(aide, INDEF, &[p, x, y, c]);
    }
    enchainer(m, p, b, n, 0)
}
/// `N.puisNu(promesse, oui, non)` : `then` sans consulter la classe.
pub fn then_nu(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let p = a(m, b, n, 0);
    enchainer(m, p, b, n, 1)
}
fn enchainer(m: &mut Vm, p: V, b: u32, n: u32, de: u32) -> Res {
    let [f, g] = [de, de + 1].map(|i| Some(a(m, b, n, i)).filter(|&f| m.appelable(f)).unwrap_or(INDEF));
    let d = neuve(m);
    let q = m.proto_de(p);
    if q != m.rac[rac::P_PROMESSE] {
        m.changer_proto(d, q);
    }
    let r = vals_de(m, &[ent(0), f, g, d]);
    suivre(m, p, r);
    Ok(d)
}
/// Paire [resolve, reject] ; seule la première des deux agit.
fn bascules(m: &mut Vm, p: V) -> (R, R) {
    let d = vals_de(m, &[p, FAUX]);
    let f = m.fonction_liee(numero("resoudre"), d);
    (f, m.fonction_liee(numero("rejeter"), d))
}
fn premiere(m: &mut Vm, b: u32) -> Option<V> {
    let d = m.t.l(m.pl(b - 1), 4);
    if m.t.l(d, 3) == VRAI {
        return None;
    }
    m.t.e(d, 3, VRAI);
    Some(m.t.l(d, 2))
}
pub fn p_resoudre(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    if let Some(p) = premiere(m, b) {
        let v = a(m, b, n, 0);
        resoudre(m, p, v);
    }
    Ok(INDEF)
}
pub fn p_rejeter(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    if let Some(p) = premiere(m, b) {
        let v = a(m, b, n, 0);
        regler(m, p, 2, v);
    }
    Ok(INDEF)
}
/// N.promesse(prototype) : [promesse, resolve, reject]
pub fn p_neuve(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let p = neuve(m);
    let q = a(m, b, n, 0);
    if m.t.est_objet(q) {
        m.changer_proto(p, q);
    }
    let (f, g) = bascules(m, p);
    let t = m.tableau(3);
    [p, f, g].iter().for_each(|&x| m.pousser(t, x));
    Ok(t)
}
pub fn p_de(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let v = a(m, b, n, 0);
    de(m, v)
}
pub fn p_est(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let v = a(m, b, n, 0);
    Ok(bool_v(cellule(m, v).is_some()))
}
pub fn microtache(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let f = a(m, b, n, 0);
    if !m.appelable(f) {
        return Err(m.erreur("TypeError: The callback provided is not a function"));
    }
    tache(m, &[ent(3), f, INDEF, INDEF, ent(0)]);
    Ok(INDEF)
}
impl Vm {
    /// Exécute les microtâches en attente ; appelé quand aucun script ne tourne. Rend les erreurs non attrapées.
    pub fn vider_taches(&mut self) -> Vec<String> {
        let mut erreurs = vec![];
        loop {
            // Une chaîne sans fin de micro-tâches ne doit pas retenir un `waitAsync` échu.
            if self.fils.is_some() && self.tete_taches % 64 == 0 {
                self.recolter_attentes();
            }
            let f = self.rac[rac::TACHES];
            let n = self.t.l(f, 4);
            if self.tete_taches >= n {
                break;
            }
            let t = self.el(f, self.tete_taches);
            self.mettre_el(f, self.tete_taches, INDEF);
            self.tete_taches += 1;
            if self.tete_taches == n {
                self.t.e(f, 4, 0);
                self.tete_taches = 0;
            }
            let [g, h, v, d, e] = [2, 3, 4, 5, 6].map(|i| self.t.l(t, i));
            match val_ent(g) {
                0 if h == INDEF => regler(self, d, val_ent(e), v),
                0 => {
                    self.rac[rac::TACHE] = d;
                    let r = self.appeler_sommet(h, INDEF, &[v]);
                    let d = self.rac[rac::TACHE];
                    match r {
                        Ok(v) => resoudre(self, d, v),
                        Err(v) => regler(self, d, 2, v),
                    }
                }
                1 => {
                    let f = self.rac[rac::REPRISE];
                    if let Err(e) = self.appeler_sommet(f, INDEF, &[d, ent((val_ent(e) == 2) as i32), v]) {
                        erreurs.push(self.decrire(e));
                    }
                }
                2 => {
                    let (r, j) = bascules(self, d);
                    self.rac[rac::TACHE] = j;
                    if let Err(e) = self.appeler_sommet(h, v, &[r, j]) {
                        let j = self.rac[rac::TACHE];
                        let _ = self.appeler_sommet(j, INDEF, &[e]);
                    }
                }
                _ => {
                    if let Err(e) = self.appeler_sommet(h, INDEF, &[]) {
                        erreurs.push(self.decrire(e));
                    }
                }
            }
            self.rac[rac::TACHE] = 0;
        }
        // Rejets que personne n'a suivis entre-temps.
        let l = self.rac[rac::REJETS];
        for i in 0..self.t.l(l, 4) {
            let p = self.el(l, i);
            if let Some((_, v, false)) = etat(self, p) {
                erreurs.push(format!("Uncaught (in promise) {}", self.decrire(v)));
            }
        }
        if self.t.l(l, 4) > 0 {
            self.rac[rac::REJETS] = self.tableau(0);
        }
        erreurs
    }
}
