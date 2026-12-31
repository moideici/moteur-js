//! Appels terminaux, **en option** : désactivés par défaut, activés par la directive
//! `"use tail calls"` en tête de script ou de fonction (héritée par les fonctions qu'elle contient),
//! ou par l'hôte (`Globales::appels_terminaux`). Seul le code strict est concerné.
//!
//! Éteints, rien ne change dans le code produit.
use super::*;

const DIRECTIVE: &str = "use tail calls";

pub(super) fn demandes(d: &[Directive]) -> bool {
    d.iter().any(|d| d.directive == DIRECTIVE)
}

impl<'a> Comp<'a, '_> {
    /// Un `return f()` écrit ici libérerait-il le cadre avant l'appel ?
    pub(super) fn en_queue(&mut self) -> bool {
        let actif = self.terminaux;
        let niveaux = self.c.len();
        let h = self.h();
        actif && niveaux > 1 && !h.gen && !h.asy && h.essais == 0 && h.finals.is_empty() && h.f.drapeaux & F_LAXE == 0
    }
    /// `return e`, les appels en position terminale de `e` libérant le cadre.
    pub(super) fn retour_terminal(&mut self, e: &'a Expression<'a>) -> E {
        let sauve = self.h().libre;
        match e {
            Expression::ParenthesizedExpression(p) => self.retour_terminal(&p.expression)?,
            Expression::SequenceExpression(s) => {
                let (d, l) = s.expressions.split_last().unwrap();
                for x in l {
                    self.effet(x)?;
                }
                self.retour_terminal(d)?;
            }
            Expression::ConditionalExpression(c) => {
                let f = self.condition(&c.test, false)?;
                self.retour_terminal(&c.consequent)?;
                self.poser(f)?;
                self.retour_terminal(&c.alternate)?;
            }
            Expression::LogicalExpression(l) => {
                let r = self.expr(&l.left)?;
                // Saute au second opérande quand le premier ne décide pas.
                let j = self.emet(match l.operator {
                    LogicalOperator::And => Op::SautV,
                    LogicalOperator::Or => Op::SautF,
                    LogicalOperator::Coalesce => Op::SautRien,
                }, r, 0, 0);
                self.rendre(Some(r));
                self.poser(vec![j])?;
                self.retour_terminal(&l.right)?;
            }
            e => {
                let r = self.expr(e)?;
                let appel = matches!(e, Expression::CallExpression(_) | Expression::TaggedTemplateExpression(_) | Expression::ChainExpression(_));
                if let Some(i) = self.h().f.ins.last_mut().filter(|_| appel) {
                    let (op, a) = (*i as u16, (*i >> 16) as u16);
                    let nu = op == Op::AppelNu as u16;
                    let eval = op == Op::EvalDirect as u16;
                    if (nu || eval || op == Op::Appel as u16) && a == r {
                        // Bits hauts du nombre d'arguments : 15, `this` indéfini ; 14, écrit `eval(…)`.
                        *i = *i & !0xffff | Op::AppelTerminal as u64 | (nu as u64) << 63 | (eval as u64) << 62;
                    }
                }
                self.rendre(Some(r));
            }
        }
        self.h().libre = sauve;
        Ok(())
    }
}
