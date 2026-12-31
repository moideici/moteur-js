//! `AppelTerminal` : la fonction appelée reprend la place du cadre courant.
use super::*;

impl Vm {
    /// Place l'appel écrit en pile[bas] (`argc` arguments) à la place du cadre courant, s'il s'y prête :
    /// un appel simple d'une fonction ordinaire, depuis un appel simple. Rend le nouveau `bas`, ou `None`
    /// pour un appel ordinaire (l'instruction `Rendre` qui suit fait alors le reste).
    pub(super) fn reprendre_cadre(&mut self, bas: u32, argc: u32) -> Option<(u32, u16)> {
        let c = self.cadres.last()?;
        let (base, nt, dst, js) = (c.base, c.nt, c.dst, c.genre == Genre::Js && c.gen == 0);
        let f = self.pl(bas);
        if !js || nt != 0 || !self.t.est(f, k::FON) || est_ent(self.t.l(f, 3)) {
            return None;
        }
        let dr = val_ent(self.t.l(self.t.l(f, 3), 5)) as u32;
        if dr & (F_CLASSE | F_GEN | F_ASYNC) != 0 {
            return None;
        }
        // SAFETY : les deux plages sont dans la pile ; `copy` admet leur recouvrement.
        unsafe { std::ptr::copy(self.pile.add(bas as usize), self.pile.add(base as usize - 1), argc as usize + 2) };
        self.cadres.pop();
        Some((base - 1, dst))
    }
}
