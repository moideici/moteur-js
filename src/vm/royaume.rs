//! Royaumes multiples (`ShadowRealm`, `$262.createRealm`) : chacun a son objet global et ses objets de
//! base dans le même tas. Les noyaux ne diffèrent que par la table des racines, échangée quand le code
//! courant change de royaume. Tant qu'il n'y en a qu'un, rien ne change : un booléen à tester.

use super::{rac, Vm};
use crate::natif::a;
use crate::vm::Res;
use crate::tas::*;

/// Décalage, dans les drapeaux d'un code, du numéro de son royaume (0 : le principal).
pub const DECALAGE: u32 = 16;

/// Racines communes à tous les royaumes : atomes, symboles, files de tâches, hôte.
fn partagee(i: usize) -> bool {
    use rac::*;
    matches!(i, SYMS | LEVE | A_LENGTH | A_PROTOTYPE | A_CONSTRUCTOR | A_NAME | A_MESSAGE | T_VIDE | A_TOSTRING | S_INTERNE | S_CHAMPS | S_ITER | S_ASYNC | S_PRIM | S_TAG | S_INST | A_VALUE | A_DONE | A_NEXT | A_RETURN | A_VALUEOF | TACHES | TACHE | SENT | SENT_V | A_THEN | A_STACK | A_GET | A_SET | REJETS | NOMMEUR | REGEX_SUJET | S_UNSCOPABLES | A_CALLER | A_ARGUMENTS | S_PILE | CONNUS | ATTENTES | MODULES_HOTE)
        || (T_VRAI..=T_NUL).contains(&i)
        || (HOTE..HOTE + 8).contains(&i)
        || (TYPES..P_BIG).contains(&i)
}

impl Vm {
    /// La table des racines du royaume `r`, courante ou rangée.
    pub(crate) fn racines_de(&self, r: u32) -> &[u32] {
        if r == self.courant { &self.rac } else { &self.royaumes[r as usize] }
    }
    pub(crate) fn nombre_royaumes(&self) -> u32 {
        self.royaumes.len() as u32
    }
    /// Fait de `r` le royaume courant.
    pub(crate) fn vers_royaume(&mut self, r: u32) {
        if r == self.courant {
            return;
        }
        let mut t = std::mem::take(&mut self.royaumes[r as usize]);
        for (i, v) in t.iter_mut().enumerate() {
            if partagee(i) {
                *v = self.rac[i];
            }
        }
        self.royaumes[self.courant as usize] = std::mem::replace(&mut self.rac, t);
        self.courant = r;
    }
    /// Nouveau royaume, avec ses propres objets de base ; le royaume courant ne change pas.
    pub fn creer_royaume(&mut self) -> Option<u32> {
        if self.royaumes.is_empty() {
            self.royaumes.push(vec![]);
            self.multi = true;
        }
        let r = self.royaumes.len() as u32;
        if r >= 1000 {
            return None;
        }
        let avant = self.courant;
        let neuve = (0..rac::N).map(|i| if partagee(i) { self.rac[i] } else { 0 }).collect();
        self.royaumes.push(neuve);
        self.vers_royaume(r);
        self.intrinseques();
        self.vers_royaume(avant);
        Some(r)
    }
    /// Le royaume d'une fonction : écrit dans son code, sinon celui de son `Function.prototype`.
    pub(crate) fn royaume_de(&mut self, mut f: V) -> u32 {
        // Un proxy a le royaume de sa cible.
        while est_ref(f) && self.t.sorte(f) == k::PROXY {
            f = self.t.l(f, 3);
        }
        if !est_ref(f) || self.t.sorte(f) != k::FON {
            return self.courant;
        }
        let code = self.t.l(f, 3);
        if !est_ent(code) {
            return val_ent(self.t.l(code, 5)) as u32 >> DECALAGE;
        }
        let mut p = f;
        for _ in 0..8 {
            p = self.proto_de(p);
            if !est_ref(p) {
                break;
            }
            if let Some(r) = (0..self.nombre_royaumes()).find(|&r| self.racines_de(r)[rac::P_FON] == p) {
                return r;
            }
        }
        self.courant
    }
    /// Table des variables du royaume dont `o` est l'objet global.
    pub(crate) fn glob_de(&self, o: R) -> R {
        if !self.multi || self.rac[rac::GLOBJ] == o {
            return self.rac[rac::GLOB];
        }
        (0..self.nombre_royaumes()).map(|r| self.racines_de(r)).find(|t| t[rac::GLOBJ] == o).map_or(self.rac[rac::GLOB], |t| t[rac::GLOB])
    }
    /// Royaume dont `o` est l'objet global.
    pub(crate) fn royaume_global(&self, o: V) -> u32 {
        (0..self.nombre_royaumes()).find(|&r| self.racines_de(r)[rac::GLOBJ] == o).unwrap_or(self.courant)
    }
    /// Le `prototype` d'un constructeur : dans la fonction même, ou en propriété.
    fn prototype_pose(&mut self, f: V) -> Option<V> {
        if !self.t.est(f, k::FON) {
            return None;
        }
        match self.t.l(f, 6) {
            0 => {
                let c = self.rac[rac::A_PROTOTYPE];
                self.propre(f, c)
            }
            p => Some(p),
        }
    }
    /// Le prototype du royaume `r` qui correspond à `p`, prototype du royaume courant : un objet de base
    /// connu du noyau, sinon le `prototype` du constructeur de même nom. Rien n'est tenu à l'avance.
    pub(crate) fn pendant_proto(&mut self, p: V, r: u32) -> V {
        if r == self.courant || !self.t.est_objet(p) {
            return p;
        }
        if let Some(q) = self.pendant(p, r) {
            return q;
        }
        // `%GeneratorFunction.prototype%` et ses voisins (le prototype est le mot 1 d'une forme).
        for i in [rac::F_GENFN, rac::F_ASFN, rac::F_AGFN] {
            if self.t.l(self.rac[i], 1) == p {
                let f = self.racines_de(r)[i];
                return self.t.l(f, 1);
            }
        }
        let c = self.rac[rac::A_CONSTRUCTOR];
        let Some(f) = self.propre(p, c).filter(|&f| self.t.est(f, k::FON)) else { return p };
        let cle = self.rac[rac::A_NAME];
        let Ok(nom) = self.lire(f, cle) else { return p };
        if !self.t.est_texte(nom) {
            return p;
        }
        let nom = self.rust(nom);
        let avant = self.courant;
        self.vers_royaume(r);
        let q = self.prototype_nomme(&nom);
        self.vers_royaume(avant);
        q.unwrap_or(p)
    }
    /// La globale du royaume `r` qui porte le nom du constructeur `f`.
    pub(crate) fn pendant_constructeur(&mut self, f: V, r: u32) -> V {
        let cle = self.rac[rac::A_NAME];
        let Ok(nom) = self.lire(f, cle) else { return f };
        if !self.t.est_texte(nom) {
            return f;
        }
        let nom = self.rust(nom);
        let avant = self.courant;
        self.vers_royaume(r);
        let g = self.rac[rac::GLOBJ];
        let q = self.lire_nom(g, &nom).unwrap_or(f);
        self.vers_royaume(avant);
        q
    }
    /// `prototype` du constructeur `nom` du royaume courant, global ou rangé sous `Intl` ou `Temporal`.
    fn prototype_nomme(&mut self, nom: &str) -> Option<V> {
        let g = self.rac[rac::GLOBJ];
        for espace in ["", "Intl", "Temporal"] {
            let o = if espace.is_empty() { g } else { self.lire_nom(g, espace).ok()? };
            let f = self.lire_nom(o, nom).ok()?;
            if let Some(q) = self.prototype_pose(f) {
                return Some(q);
            }
        }
        None
    }
    /// L'objet de base du royaume `r` qui correspond à `p`, objet de base du royaume courant.
    pub(crate) fn pendant(&self, p: V, r: u32) -> Option<V> {
        if r == self.courant || p == 0 {
            return None;
        }
        let i = (1..rac::N).find(|&i| !partagee(i) && self.rac[i] == p)?;
        Some(self.racines_de(r)[i])
    }
}

/// `new ShadowRealm()` : l'objet global d'un royaume neuf.
pub fn isole(m: &mut Vm, _: u32, _: u32, _: bool) -> Res {
    let Some(r) = m.creer_royaume() else { return Err(m.erreur("RangeError: too many realms")) };
    Ok(m.racines_de(r)[rac::GLOBJ])
}
/// `N.isoleCompiler(global, source)` : le programme compilé dans ce royaume, sans être lancé ; il lève
/// l'erreur de syntaxe, ce qui la distingue de ce que lève son exécution.
pub fn compiler(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (g, s) = (a(m, b, n, 0), a(m, b, n, 1));
    let src = m.rust(s);
    let (avant, r) = (m.courant, m.royaume_global(g));
    m.vers_royaume(r);
    let f = m.compiler(&src);
    m.vers_royaume(avant);
    f
}
