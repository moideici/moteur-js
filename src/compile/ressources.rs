//! Gestion explicite des ressources : `using` et `await using`.
//!
//! Une liste d'instructions qui en déclare est protégée comme par un `finally` : les ressources,
//! notées au fil des déclarations, sont libérées à chaque sortie, de la dernière à la première.
//! Ce qui s'exécute est écrit dans `base.js` (racine `ressources`).
use super::*;

/// `Some(attend)` pour une déclaration `using` ou `await using`.
pub(super) fn sorte(v: &VariableDeclaration) -> Option<bool> {
    match v.kind {
        VariableDeclarationKind::Using => Some(false),
        VariableDeclarationKind::AwaitUsing => Some(true),
        _ => None,
    }
}
/// Ce que déclarent directement ces instructions ; `Some(true)` : au moins un `await using`.
pub(super) fn declarees(l: &[Statement]) -> Option<bool> {
    l.iter().filter_map(|s| if let Statement::VariableDeclaration(v) = s { sorte(v) } else { None }).reduce(|a, b| a || b)
}

impl<'a> Comp<'a, '_> {
    /// r ← `ressources.nom(args…)`
    fn aide(&mut self, nom: &str, args: &[Rg]) -> E<Rg> {
        let f = self.reg();
        let ceci = self.reg();
        self.emet32(Op::Racine, ceci, crate::vm::rac::RESSOURCES as u32);
        self.lire_membre(f, ceci, &Cle::Nom(nom.into()))?;
        for &x in args {
            let r = self.reg();
            self.emet(Op::Copie, r, x, 0);
        }
        self.emet(Op::Appel, f, f, args.len() as u16);
        Ok(f)
    }
    /// Compile `corps`, puis libère les ressources qu'il a déclarées, quelle que soit la sortie.
    pub(super) fn proteger(&mut self, attend: bool, corps: impl FnOnce(&mut Self) -> E) -> E {
        let avant = self.h().libre;
        let etat = self.reg();
        let r = self.aide("neuf", &[])?;
        self.emet(Op::Copie, etat, r, 0);
        self.h().libre = etat + 1;
        let e = self.emet(Op::Essayer, 0, 0, 0);
        let h = self.h();
        let (ctx, essais, ressource) = (h.ctx, h.essais, h.ressource);
        h.essais += 1;
        h.ressource = etat;
        h.finals.push(Final { bloc: None, iter: etat, ctx, essais, jetable: Some(attend) });
        let fait = corps(self);
        let h = self.h();
        h.finals.pop();
        h.essais -= 1;
        h.ressource = ressource;
        fait?;
        self.emet(Op::FinEssai, 1, 0, 0);
        self.liberer(etat, attend)?;
        let j = self.emet(Op::Saut, 0, 0, 0);
        // Exception, ou `return()` d'un générateur : notée, puis relancée après les libérations.
        self.poser(vec![e])?;
        let r = self.reg();
        self.emet(Op::Attrape, r, 0, 0);
        self.aide("noter", &[etat, r])?;
        self.liberer(etat, attend)?;
        self.emet(Op::Lever, r, 0, 0);
        self.poser(vec![j])?;
        self.h().libre = avant;
        Ok(())
    }
    /// Libère les ressources de `etat`, et lève l'erreur retenue s'il y en a une.
    pub(super) fn liberer(&mut self, etat: Rg, attend: bool) -> E {
        let avant = self.h().libre;
        if !attend {
            self.aide("finir", &[etat])?;
        } else {
            let debut = self.ici();
            let v = self.aide("etape", &[etat])?;
            let fin = self.emet(Op::SautSeg, v, etat, 0);
            let e = self.emet(Op::Essayer, 0, 0, 0);
            self.h().essais += 1;
            let a = self.reg();
            self.attendre(a, v);
            self.h().essais -= 1;
            self.emet(Op::FinEssai, 1, 0, 0);
            let j = self.emet(Op::Saut, 0, 0, 0);
            self.viser(j, debut)?;
            self.poser(vec![e])?;
            let r = self.reg();
            self.emet(Op::Attrape, r, 0, 0);
            self.aide("noter", &[etat, r])?;
            let j = self.emet(Op::Saut, 0, 0, 0);
            self.viser(j, debut)?;
            self.poser(vec![fin])?;
            self.aide("conclure", &[etat])?;
        }
        self.h().libre = avant;
        Ok(())
    }
    /// `ressources.ajouter(etat, v, attend)`
    pub(super) fn noter_ressource(&mut self, etat: Rg, v: Rg, attend: Rg) -> E {
        self.aide("ajouter", &[etat, v, attend])?;
        Ok(())
    }
    /// `using x = e` : la valeur est notée avant d'être liée à `x`.
    pub(super) fn ressources(&mut self, v: &'a VariableDeclaration<'a>, attend: bool) -> E {
        for d in &v.declarations {
            let sauve = self.h().libre;
            let (BindingPattern::BindingIdentifier(b), Some(e)) = (&d.id, &d.init) else { return Err("SyntaxError: déclaration using".into()) };
            let s = b.symbol_id.get().unwrap();
            let l = self.lieux[&s];
            let r = self.nommer(e, &b.name, None)?;
            let etat = self.h().ressource;
            let a = self.imm(None, if attend { VRAI } else { FAUX });
            let x = self.aide("ajouter", &[etat, r, a])?;
            self.ecrire(l, x);
            self.h().libre = sauve;
        }
        Ok(())
    }
}
