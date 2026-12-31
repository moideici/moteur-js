//! Annexe B.3.3 : hors du mode strict, une fonction déclarée dans un bloc est une liaison de ce bloc, et
//! de plus, si aucune déclaration `let`, `const` ou `class` ne s'y oppose, une variable de la fonction
//! qui reçoit sa valeur quand la déclaration est exécutée. L'analyse d'`oxc` n'en fait qu'une ; les deux
//! sont rétablies ici.
use oxc_ast::ast::*;
use oxc_ast_visit::{walk, Visit};
use oxc_semantic::{NodeId, Scoping};
use oxc_span::Span;
use oxc_str::Ident;
use oxc_syntax::scope::{ScopeFlags, ScopeId};
use oxc_syntax::symbol::{SymbolFlags, SymbolId};
use rustc_hash::{FxHashMap, FxHashSet};

struct Releve<'a, 'b> {
    portees: Vec<ScopeId>,
    /// (nom, déclaration, portée du bloc), ou clause d'un `if` (sans bloc à elle).
    blocs: Vec<(Ident<'a>, &'b Function<'a>, ScopeId, bool)>,
    /// Déclarées au niveau d'une fonction ou du script : `var` et fonctions.
    hautes: FxHashSet<SymbolId>,
    /// Paramètres de `catch` à motif : ils s'opposent au `var`.
    motifs: FxHashSet<SymbolId>,
    /// Paramètres : jamais doublés.
    parametres: FxHashSet<SymbolId>,
}
impl<'a, 'b> Releve<'a, 'b> {
    fn noter(&mut self, f: &'b Function<'a>, clause: bool) {
        if let (Some(i), false, false, FunctionType::FunctionDeclaration) = (&f.id, f.r#async, f.generator, f.r#type) {
            if let Some(&p) = self.portees.last() {
                self.blocs.push((i.name, f, p, clause));
            }
        }
    }
    fn liste(&mut self, l: &'b [Statement<'a>]) {
        for s in l {
            if let Statement::FunctionDeclaration(f) = s {
                self.noter(f, false);
            }
        }
    }
    fn haut(&mut self, l: &[Statement<'a>]) {
        for s in l {
            if let Statement::FunctionDeclaration(f) = s {
                self.hautes.extend(f.id.as_ref().and_then(|i| i.symbol_id.get()));
            }
        }
    }
}
/// Parcours qui garde des références dans l'arbre.
impl<'a, 'b> Releve<'a, 'b> {
    fn instruction(&mut self, s: &'b Statement<'a>) {
        match s {
            Statement::BlockStatement(b) => {
                if let Some(s) = b.scope_id.get() {
                    self.portees.push(s);
                    self.liste(&b.body);
                    self.portees.pop();
                }
            }
            Statement::SwitchStatement(x) => {
                if let Some(s) = x.scope_id.get() {
                    self.portees.push(s);
                    x.cases.iter().for_each(|c| self.liste(&c.consequent));
                    self.portees.pop();
                }
            }
            Statement::IfStatement(x) => {
                for s in std::iter::once(&x.consequent).chain(&x.alternate) {
                    if let Statement::FunctionDeclaration(f) = s {
                        self.noter(f, true);
                    }
                }
            }
            _ => {}
        }
    }
}
impl<'a> Visit<'a> for Releve<'a, 'a> {
    fn enter_scope(&mut self, _: ScopeFlags, s: &std::cell::Cell<Option<ScopeId>>) {
        self.portees.extend(s.get());
    }
    fn leave_scope(&mut self) {
        self.portees.pop();
    }
    fn visit_statement(&mut self, s: &Statement<'a>) {
        // SAFETY : l'arbre vit dans l'arène, qui dure autant que `'a` et survit à ce relevé.
        let durable: &'a Statement<'a> = unsafe { &*(s as *const Statement<'a>) };
        self.instruction(durable);
        walk::walk_statement(self, s)
    }
    fn visit_program(&mut self, p: &Program<'a>) {
        self.haut(&p.body);
        walk::walk_program(self, p)
    }
    fn visit_function_body(&mut self, b: &FunctionBody<'a>) {
        self.haut(&b.statements);
        walk::walk_function_body(self, b)
    }
    fn visit_variable_declaration(&mut self, v: &VariableDeclaration<'a>) {
        if v.kind.is_var() {
            for x in &v.declarations {
                self.hautes.extend(x.id.get_binding_identifiers().into_iter().filter_map(|i| i.symbol_id.get()));
            }
        }
        walk::walk_variable_declaration(self, v)
    }
    fn visit_catch_parameter(&mut self, p: &CatchParameter<'a>) {
        if !matches!(p.pattern, BindingPattern::BindingIdentifier(_)) {
            self.motifs.extend(p.pattern.get_binding_identifiers().into_iter().filter_map(|i| i.symbol_id.get()));
        }
        walk::walk_catch_parameter(self, p)
    }
    fn visit_formal_parameters(&mut self, p: &FormalParameters<'a>) {
        for x in &p.items {
            self.parametres.extend(x.pattern.get_binding_identifiers().into_iter().filter_map(|i| i.symbol_id.get()));
        }
        if let Some(x) = &p.rest {
            self.parametres.extend(x.rest.argument.get_binding_identifiers().into_iter().filter_map(|i| i.symbol_id.get()));
        }
        walk::walk_formal_parameters(self, p)
    }
}

/// Annexe B.3.4 : `if (x) function f() {}` se comporte comme `if (x) { function f() {} }`. Le texte est
/// d'abord parcouru : l'arbre n'est retouché que si cette forme peut s'y trouver.
pub fn peut_entourer(src: &str) -> bool {
    src.match_indices("function").any(|(i, _)| {
        let avant = src[..i].trim_end();
        avant.ends_with(')') || avant.ends_with("else")
    })
}
pub struct Entourer<'a> {
    pub al: &'a oxc_allocator::Allocator,
    pub b: oxc_ast::builder::AstBuilder<'a>,
    pub strict: bool,
}
impl<'a> oxc_ast_visit::VisitMut<'a> for Entourer<'a> {
    fn visit_function(&mut self, f: &mut Function<'a>, flags: ScopeFlags) {
        let avant = self.strict;
        self.strict |= f.body.as_ref().is_some_and(|b| b.directives.iter().any(|d| d.directive == "use strict"));
        oxc_ast_visit::walk_mut::walk_function(self, f, flags);
        self.strict = avant;
    }
    fn visit_class(&mut self, c: &mut Class<'a>) {
        let avant = std::mem::replace(&mut self.strict, true);
        oxc_ast_visit::walk_mut::walk_class(self, c);
        self.strict = avant;
    }
    fn visit_if_statement(&mut self, x: &mut IfStatement<'a>) {
        oxc_ast_visit::walk_mut::walk_if_statement(self, x);
        if self.strict {
            return;
        }
        for s in std::iter::once(&mut x.consequent).chain(&mut x.alternate) {
            if let Statement::FunctionDeclaration(f) = s {
                let span = f.span;
                let ancien = std::mem::replace(s, Statement::new_empty_statement(span, &self.b));
                *s = Statement::new_block_statement(span, oxc_allocator::Vec::from_array_in([ancien], &self.al), &self.b);
            }
        }
    }
}

fn dans(sc: &Scoping, mut s: ScopeId, bloc: ScopeId) -> bool {
    loop {
        if s == bloc {
            return true;
        }
        match sc.scope_parent_id(s) {
            Some(p) => s = p,
            None => return false,
        }
    }
}
/// Déplace une liaison vers un bloc : les usages hors de lui cherchent plus haut.
fn deplacer<'a>(sc: &mut Scoping, symbole: SymbolId, nom: Ident<'a>, vers: ScopeId) {
    let depuis = sc.symbol_scope_id(symbole);
    let usages: Vec<_> = sc.get_resolved_reference_ids(symbole).to_vec();
    sc.remove_binding(depuis, nom);
    sc.add_binding(vers, nom, symbole);
    sc.set_symbol_scope_id(symbole, vers);
    for x in usages {
        if dans(sc, sc.get_reference(x).scope_id(), vers) {
            continue;
        }
        sc.delete_resolved_reference(symbole, x);
        match sc.find_binding(sc.get_reference(x).scope_id(), nom) {
            Some(v) => {
                sc.get_reference_mut(x).set_symbol_id(v);
                sc.add_resolved_reference(v, x);
            }
            None => {
                sc.get_reference_mut(x).clear_symbol_id();
                sc.add_root_unresolved_reference(nom, x);
            }
        }
    }
}
/// Une déclaration `let` empêche-t-elle d'écrire `var nom` dans `bloc` ?
fn interdit(sc: &Scoping, motifs: &FxHashSet<SymbolId>, depuis: ScopeId, var: ScopeId, nom: Ident) -> bool {
    let mut s = Some(depuis);
    loop {
        let Some(x) = s else { return false };
        if let Some(b) = sc.get_binding(x, nom) {
            let f = sc.symbol_flags(b);
            // Le paramètre simple d'un `catch` se laisse redéclarer ; au niveau de la fonction, seuls
            // `let`, `const` et `class` s'y opposent.
            let lexical = if x == var { f.is_block_scoped() && !f.contains(SymbolFlags::Function) } else { (f.is_block_scoped() || f.contains(SymbolFlags::Function)) && !f.is_catch_variable() };
            if lexical || motifs.contains(&b) {
                return true;
            }
        }
        if x == var {
            return false;
        }
        s = sc.scope_parent_id(x);
    }
}
/// Rend, pour chaque déclaration concernée (par son début), la variable à écrire quand elle s'exécute.
pub fn retablir<'a>(prog: &'a Program<'a>, sc: &mut Scoping) -> FxHashMap<u32, SymbolId> {
    let mut r = Releve { portees: vec![], blocs: vec![], hautes: Default::default(), motifs: Default::default(), parametres: Default::default() };
    let mut sortie = FxHashMap::default();
    if sc.scope_flags(sc.root_scope_id()).is_strict_mode() {
        return sortie;
    }
    r.visit_program(prog);
    // Les blocs extérieurs d'abord : leurs liaisons rétablies comptent pour ceux qu'ils contiennent.
    r.blocs.sort_by_key(|x| x.1.span.start);
    let mut propres: FxHashMap<(ScopeId, &str), SymbolId> = Default::default();
    for (nom, f, bloc, clause) in r.blocs {
        if sc.scope_flags(bloc).is_strict_mode() {
            continue;
        }
        let id = f.id.as_ref().unwrap();
        let Some(symbole) = id.symbol_id.get() else { continue };
        let mut var = bloc;
        while !sc.scope_flags(var).is_var() {
            let Some(p) = sc.scope_parent_id(var) else { break };
            var = p;
        }
        if !clause && bloc == var {
            continue;
        }
        // `oxc` a pu monter la liaison ; une clause d'`if` peut partager celle d'une autre déclaration.
        let montee = !clause && sc.symbol_scope_id(symbole) == var;
        let partagee = r.hautes.contains(&symbole) || r.parametres.contains(&symbole) || (clause && sc.symbol_flags(symbole).is_block_scoped());
        let mut liaison = symbole;
        // Liée par un autre bloc : `oxc` a confondu deux déclarations de même nom.
        let ailleurs = !clause && sc.symbol_scope_id(symbole) != bloc && sc.symbol_scope_id(symbole) != var;
        if montee || ailleurs || (partagee && (clause || sc.symbol_scope_id(symbole) == var)) {
            if partagee || ailleurs {
                liaison = *propres.entry((bloc, nom.as_str())).or_insert_with(|| {
                    let v = sc.create_symbol(id.span, nom, SymbolFlags::Function, bloc, NodeId::DUMMY);
                    if !clause {
                        sc.add_binding(bloc, nom, v);
                    }
                    v
                });
                id.symbol_id.set(Some(liaison));
            } else {
                sc.remove_binding(var, nom);
                sc.add_binding(bloc, nom, symbole);
                sc.set_symbol_scope_id(symbole, bloc);
            }
        }
        // Une clause d'`if` est à elle seule un bloc : ce que déclare celui qui l'entoure compte.
        let depuis = if clause { Some(bloc) } else { sc.scope_parent_id(bloc) };
        let lexical = clause && sc.symbol_flags(symbole).is_block_scoped();
        let ecrite = !lexical && nom.as_str() != "arguments" && !depuis.is_some_and(|d| interdit(sc, &r.motifs, d, var, nom)) && !sc.get_binding(var, nom).is_some_and(|b| r.parametres.contains(&b));
        let cible = ecrite.then(|| {
            sc.get_binding(var, nom).unwrap_or_else(|| {
                let v = sc.create_symbol(Span::default(), nom, SymbolFlags::FunctionScopedVariable, var, NodeId::DUMMY);
                sc.add_binding(var, nom, v);
                v
            })
        });
        if let Some(c) = cible {
            sortie.insert(f.span.start, c);
        }
        let seule = clause && cible.is_none() && !r.hautes.contains(&symbole) && !r.parametres.contains(&symbole) && !lexical;
        if let (true, Some(dedans)) = (seule, f.scope_id.get()) {
            if sc.symbol_scope_id(symbole) == var {
                deplacer(sc, symbole, nom, dedans);
            }
        }
        // Un `let` de même nom qu'`oxc` a hissé avec la fonction de la clause retourne dans son bloc.
        if lexical && bloc != var && sc.symbol_scope_id(symbole) == var {
            deplacer(sc, symbole, nom, bloc);
        }
        // Les usages hors du bloc désignaient la fonction : ils vont à la variable, ou à ce qui reste.
        if clause || !(montee || liaison != symbole) {
            continue;
        }
        let usages: Vec<_> = sc.get_resolved_reference_ids(symbole).to_vec();
        for x in usages {
            let ici = dans(sc, sc.get_reference(x).scope_id(), bloc);
            let vers = match (ici, liaison != symbole) {
                (true, true) => Some(liaison),
                (true, false) | (false, true) => continue,
                (false, false) => cible.or_else(|| sc.find_binding(sc.get_reference(x).scope_id(), nom)),
            };
            sc.delete_resolved_reference(symbole, x);
            match vers {
                Some(v) => {
                    sc.get_reference_mut(x).set_symbol_id(v);
                    sc.add_resolved_reference(v, x);
                }
                None => {
                    sc.get_reference_mut(x).clear_symbol_id();
                    sc.add_root_unresolved_reference(nom, x);
                }
            }
        }
    }
    sortie
}
