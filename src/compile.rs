//! Arbre d'`oxc` → instructions. Une construction absente ne fait échouer que la fonction qui la
//! contient, et seulement si elle est appelée (`NonGere`).
use crate::code::*;
use crate::tas::{ent, tient, FAUX, INDEF, NUL, TROU, VRAI};
use oxc_allocator::Allocator;
use oxc_ast::ast::*;
use oxc_ast_visit::{walk, Visit};
use oxc_semantic::{Scoping, SemanticBuilder};
use oxc_span::{GetSpan, SourceType};
use oxc_syntax::reference::ReferenceId;
use oxc_syntax::scope::ScopeId;
use oxc_syntax::symbol::SymbolId;
use rustc_hash::{FxHashMap, FxHashSet};

mod ressources;
mod terminaux;
use ressources::{declarees, sorte};

type E<T = ()> = Result<T, String>;
type Rg = u16;

/// Table des variables globales, partagée entre les scripts.
pub trait Globales {
    fn index(&mut self, nom: &str) -> u32;
    /// Appels terminaux demandés pour tout le code (option), sans directive.
    fn appels_terminaux(&self) -> bool {
        false
    }
}

#[derive(Clone, Copy)]
enum Lieu {
    Reg(Rg),
    /// (niveau absolu de contexte, rang)
    Ctx(u16, u16),
    Global(u32),
    /// À chercher d'abord dans des objets `with` (rang dans `avecs`).
    Avec(u32),
    /// Liaison importée : (niveau du contexte du module, rang dans sa table de liens).
    Import(u16, u16),
}
/// Cases réservées au début du contexte d'un module : table des liens, `export default`, `import.meta`.
pub const CASES_MODULE: u16 = 3;
fn phase_de(p: Option<ImportPhase>) -> u8 {
    match p {
        None => 0,
        Some(ImportPhase::Source) => 1,
        Some(ImportPhase::Defer) => 2,
    }
}
/// Ce que la liaison doit savoir d'un module compilé.
#[derive(Default)]
pub struct Module {
    /// Modules demandés : adresse écrite, type d'attribut (vide sans `with`) et phase (0 ordinaire,
    /// 1 `import source`, 2 `import defer`).
    pub requetes: Vec<(String, String, u8)>,
    /// Imports, dans l'ordre de la table : requête, nom importé (`None` : l'espace de noms).
    pub imports: Vec<(u32, Option<String>)>,
    /// Exports locaux : nom exporté, rang dans le contexte.
    pub locaux: Vec<(String, u16)>,
    /// Exports repris d'un autre module : nom exporté, requête, nom là-bas (`None` : l'espace de noms).
    pub indirects: Vec<(String, u32, Option<String>)>,
    /// `export * from`.
    pub etoiles: Vec<u32>,
    /// `await` au premier niveau.
    pub attend: bool,
}
/// `finally` en attente : recopié à chaque sortie du bloc qu'il protège.
#[derive(Clone, Copy)]
struct Final<'a> {
    /// Libérer les ressources de `iter` (`true` : en attendant).
    jetable: Option<bool>,
    /// `None` : fermer l'itérateur `iter`.
    bloc: Option<&'a BlockStatement<'a>>,
    iter: Rg,
    ctx: u16,
    essais: u16,
}
/// Au-delà, les caches d'une fonction se partagent : un opérande n'en désigne que 65 536.
const PARTAGE: usize = 1 << 15;
/// Des instructions qui lisent, écrivent ou définissent ne partagent pas la même entrée.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Usage {
    Lire,
    Ecrire,
    Definir,
    /// Noms d'un littéral `{…}`, à la suite et jamais repris.
    Litteral,
}
struct Boucle {
    etiquette: Option<String>,
    sorties: Vec<usize>,
    reprises: Vec<usize>,
    boucle: bool,
    ctx: u16,
    essais: u16,
    finals: usize,
}
struct Cadre<'a> {
    finals: Vec<Final<'a>>,
    /// Registre où les `using` en cours notent leurs ressources.
    ressource: Rg,
    f: Fonction,
    libre: Rg,
    /// Dernière instruction visée par un saut : rien ne se combine avec ce qui la précède.
    cible: usize,
    /// Contextes ouverts au-dessus de cette fonction, elle comprise.
    ctx: u16,
    boucles: Vec<Boucle>,
    essais: u16,
    /// Où vit `arguments`.
    arguments: Option<Lieu>,
    /// Registres tenus par une variable.
    locaux: Vec<bool>,
    constantes: FxHashMap<String, u32>,
    /// Caches repris par nom et usage, dans une fonction qui en a trop.
    partages: FxHashMap<(u32, Usage), u16>,
    gen: bool,
    asy: bool,
    fleche: bool,
    /// Constructeur d'une classe dérivée.
    derive: bool,
    /// Initialiseur de champ.
    champ: bool,
    /// En train d'évaluer les paramètres ; l'un d'eux s'appelle-t-il `arguments` ?
    en_params: bool,
    params_arguments: bool,
    noms_params: Vec<String>,
    /// Où les fléchées lisent `new.target`.
    nouv_cible: Option<Lieu>,
    /// Constructeur dérivé dont une fléchée lit `this` ou appelle `super()` : la liaison de `this` et
    /// la fonction vivent dans un contexte, que les fléchées partagent.
    ceci: Option<(Lieu, Lieu)>,
    /// Fonction trop longue pour des sauts sur 16 bits : chacun en passe par un saut sur 32 bits.
    long: bool,
    /// Code d'`eval` : registre de la valeur rendue (la dernière instruction qui en a une).
    valeur: Option<Rg>,
}
/// Par variable : numérotées de suite, un tableau suffit.
#[derive(Clone)]
struct Table<T>(Vec<Option<T>>);
impl<T> Table<T> {
    fn get(&self, s: &SymbolId) -> Option<&T> {
        self.0[s.index()].as_ref()
    }
    fn remove(&mut self, s: &SymbolId) {
        self.0[s.index()] = None;
    }
    fn insert(&mut self, s: SymbolId, v: T) {
        self.0[s.index()] = Some(v);
    }
    fn contains_key(&self, s: &SymbolId) -> bool {
        self.0[s.index()].is_some()
    }
}
impl<T> std::ops::Index<&SymbolId> for Table<T> {
    type Output = T;
    fn index(&self, s: &SymbolId) -> &T {
        self.get(s).unwrap()
    }
}
struct Ensemble(Vec<bool>);
impl Ensemble {
    fn contains(&self, s: &SymbolId) -> bool {
        self.0[s.index()]
    }
    fn insert(&mut self, s: SymbolId) {
        self.0[s.index()] = true;
    }
}

struct Comp<'a, 'g> {
    sc: &'a Scoping,
    g: &'g mut dyn Globales,
    p: Programme,
    lieux: Table<Lieu>,
    captures: Ensemble,
    /// `let` ou `const` qu'un chemin pourrait lire avant sa déclaration.
    tot: Ensemble,
    c: Vec<Cadre<'a>>,
    noms: FxHashMap<String, u32>,
    src: &'a str,
    /// Position du script dans les scripts déjà chargés.
    decalage: u32,
    etiquette: Option<String>,
    /// Noms propres des expressions de fonction rencontrées.
    soi: FxHashSet<SymbolId>,
    /// Noms des classes en cours : constants dans leur corps.
    figes: Vec<SymbolId>,
    restes: (u16, u16),
    /// Sauts des `?.` en cours, par chaîne.
    chaines: Vec<Vec<usize>>,
    /// Classes ouvertes : identité et noms privés.
    /// Noms privés visibles, classe par classe.
    classes: Vec<Vec<(String, Prive, Option<&'static str>)>>,
    /// Contexte de l'eval direct en cours de compilation.
    eval: Contexte,
    en_eval: bool,
    /// `new.target` de l'appelant d'un eval direct.
    cible: Option<Rg>,
    /// Appels terminaux demandés pour le code en cours (voir `terminaux`).
    terminaux: bool,
    /// Drapeaux de la prochaine fonction ; `champs` : elle commence par initialiser ceux de l'objet.
    extra: u32,
    champs: bool,
    /// Objets des `with` ouverts, et portée de chacun.
    /// Objets à consulter avant les noms extérieurs : leur place, leur portée (aucune s'ils viennent de
    /// l'appelant d'un eval) et s'ils reçoivent les `var` d'un eval direct.
    avec: Vec<(Lieu, Option<ScopeId>, bool)>,
    /// Ce que l'eval direct sait de ses variables extérieures : objets hérités à consulter avant, et si
    /// elles sont de la portée des `var`.
    infos: FxHashMap<String, (u16, bool)>,
    /// Noms à chercher d'abord dans ces objets.
    avecs: Vec<(String, Vec<(Lieu, bool)>, Lieu)>,
    /// Eval direct : variables de l'appelant, par niveau de contexte et rang.
    externes: FxHashMap<String, (u16, u16)>,
    /// Débuts des fonctions à compiler avec des sauts longs, et de celles qui viennent de le demander.
    longues: Vec<u32>,
    trop_longues: Vec<u32>,
    /// Fonctions de bloc qui écrivent aussi une variable quand elles sont déclarées (annexe B).
    annexe: FxHashMap<u32, SymbolId>,
    /// Adresse du module compilé, vide pour un script : celle que voit `import()`.
    adresse: String,
}

/// Mémoire de l'arbre syntaxique, d'un bloc. Ses pages sont demandées en une fois au système : une par une,
/// elles coûteraient autant que l'analyse elle-même.
fn arene(source: usize) -> Allocator {
    let n = source * 16;
    if n < 1 << 18 {
        return Allocator::default();
    }
    let al = Allocator::with_capacity(n);
    // L'arène se remplit depuis la fin.
    let p = al.alloc(0u8) as *mut u8 as usize;
    let (a, b) = ((p - (n - 4096)).next_multiple_of(4096), p & !4095);
    if b > a {
        // SAFETY : pages entières à l'intérieur du bloc réservé ; `MADV_POPULATE_WRITE` n'en change pas le contenu. Un refus est sans effet.
        unsafe { libc::madvise(a as *mut _, b - a, 23) };
    }
    al
}
#[derive(Clone)]
enum Prive {
    Litteral(String),
    Ctx(u16, u16),
}
/// Code passé à `eval`.
#[derive(Default)]
pub struct Evalue {
    /// Variables de l'appelant d'un eval direct : nom, contextes à remonter, rang.
    pub externes: Vec<(String, u16, u16)>,
    /// Où est écrit l'eval direct : ce qu'il a le droit de nommer.
    pub contexte: Contexte,
    /// Objets `with` et de variables de l'appelant : contextes à remonter, rang, de variables ; du plus
    /// extérieur au plus proche.
    pub avecs: Vec<(u16, u16, bool)>,
    pub infos: Vec<(String, u16, bool)>,
    /// Noms qu'un `var` de l'eval ne peut pas redéclarer (`let`, `const`, `arguments` dans un paramètre).
    pub lexicales: Vec<String>,
}
#[derive(Default, Clone)]
pub struct Contexte {
    pub fonction: bool,
    pub methode: bool,
    /// Initialiseur de champ : ni `arguments` ni `super()`.
    pub champ: bool,
    pub derive: bool,
    /// Dans une fonction, fléchée comprise : les `var` y sont locaux.
    pub locale: bool,
}
pub fn compiler(src: &str, g: &mut dyn Globales, decalage: u32) -> E<Programme> {
    compiler_pour(src, g, decalage, None)
}
pub fn compiler_pour(src: &str, g: &mut dyn Globales, decalage: u32, eval: Option<&Evalue>) -> E<Programme> {
    // Une fonction qui déborde des sauts courts est recompilée avec des sauts longs, elle seule.
    let mut longues = vec![];
    loop {
        let (p, trop) = compiler_une(src, g, decalage, eval, None, &longues);
        if trop.iter().all(|x| longues.contains(x)) {
            return p;
        }
        longues.extend(trop);
    }
}
/// Module : `fonctions[0]` ouvre son contexte, hisse ses fonctions et rend la fermeture du corps.
pub fn compiler_module(src: &str, adresse: &str, g: &mut dyn Globales, decalage: u32) -> E<(Programme, Module)> {
    let mut longues = vec![];
    loop {
        let mut m = (adresse.to_string(), Module::default());
        let (p, trop) = compiler_une(src, g, decalage, None, Some(&mut m), &longues);
        if trop.iter().all(|x| longues.contains(x)) {
            return p.map(|p| (p, m.1));
        }
        longues.extend(trop);
    }
}
fn compiler_une(src: &str, g: &mut dyn Globales, decalage: u32, eval: Option<&Evalue>, module: Option<&mut (String, Module)>, longues: &[u32]) -> (E<Programme>, Vec<u32>) {
    let mut trop = vec![];
    let p = compiler_avec(src, g, decalage, eval, module, longues, &mut trop);
    if p.as_ref().is_err_and(|e| e.ends_with(TROP_LONGUE)) {
        trop.push(0);
    }
    (p, trop)
}
const TROP_LONGUE: &str = "fonction trop longue";
/// Instructions qui sautent d'après leur dernier opérande.
fn saute(op: Op) -> bool {
    use Op::*;
    matches!(op, SautV | SautF | SautNul | SautPasNul | SautRien | SautPasRien | SautIndef | SautPasIndef | SautLt | SautLe | SautGt | SautGe | SautPasLt | SautPasLe | SautPasGt | SautPasGe | SautSeg | SautSne | SautSegI | SautSneI | SautEg | SautNe | SautType | SautPasType | ClesSuite | IterSuite | IterAsyncSuite)
}
fn compiler_avec(src: &str, g: &mut dyn Globales, decalage: u32, eval: Option<&Evalue>, module: Option<&mut (String, Module)>, longues: &[u32], trop: &mut Vec<u32>) -> E<Programme> {
    let al = arene(src.len());
    let opt = oxc_parser::ParseOptions { parse_regular_expression: true, ..Default::default() };
    let sorte = if module.is_some() { SourceType::mjs() } else { SourceType::default().with_script(true) };
    let r = oxc_parser::Parser::new(&al, src, sorte).with_options(opt).parse();
    // Ce que l'appelant d'un eval direct autorise, l'analyseur, qui ne le voit pas, le refuse.
    let cx = eval.map(|e| e.contexte.clone()).unwrap_or_default();
    let externes = eval.map_or(&[][..], |e| &e.externes[..]);
    let prives: Vec<&str> = externes.iter().filter_map(|x| x.0.strip_prefix('#')).collect();
    let permis = |e: &str| {
        (cx.fonction && e.contains("new.target")) || (cx.methode && e.contains("'super'")) || prives.iter().any(|n| e.contains(&format!("'#{n}'")) || e.contains(&format!("`#{n}`")))
    };
    if let Some(e) = r.diagnostics.iter().find(|e| !permis(&e.to_string())) {
        return Err(format!("SyntaxError: {e}"));
    }
    let mut prog = r.program;
    if module.is_none() && crate::annexe::peut_entourer(src) {
        let strict = prog.directives.iter().any(|d| d.directive == "use strict");
        let b = oxc_ast::builder::AstBuilder::from_program(&al, &prog);
        oxc_ast_visit::VisitMut::visit_program(&mut crate::annexe::Entourer { al: &al, b, strict }, &mut prog);
    }
    let prog = al.alloc(prog);
    if eval.is_some() {
        let mut v = Interdits::default();
        v.visit_program(prog);
        if (cx.champ && v.arguments) || ((cx.champ || !cx.derive) && v.super_appel) {
            return Err("SyntaxError: interdit dans cet eval".into());
        }
    }
    let sem = SemanticBuilder::new().with_check_syntax_error(true).build(prog);
    if let Some(e) = sem.diagnostics.iter().find(|e| !permis(&e.to_string())) {
        return Err(format!("SyntaxError: {e}"));
    }
    let mut sc = sem.semantic.into_scoping();
    let annexe = crate::annexe::retablir(prog, &mut sc);
    let sc = &sc;
    // Capturée : lue ou écrite depuis une autre fonction que celle qui la déclare.
    let fonction = |mut s: ScopeId| loop {
        if sc.scope_flags(s).is_function() {
            return Some(s);
        }
        match sc.scope_parent_id(s) {
            Some(p) => s = p,
            None => return None,
        }
    };
    let mut d = Declarations::default();
    d.visit_program(prog);
    let mut captures = Ensemble(vec![false; sc.symbols_len()]);
    for sy in sc.symbol_ids() {
        let f = fonction(sc.symbol_scope_id(sy));
        if sc.get_resolved_references(sy).any(|r| fonction(r.scope_id()) != f) || (!d.champs.is_empty() && sc.get_resolved_reference_ids(sy).iter().any(|r| d.champs.contains(r))) {
            captures.insert(sy);
        }
    }
    // Un eval direct peut nommer tout ce qui l'entoure.
    for r in &d.evals {
        let r = sc.get_reference(*r);
        if r.symbol_id().is_some() {
            continue;
        }
        let mut s = Some(r.scope_id());
        while let Some(x) = s.filter(|&x| x != sc.root_scope_id()) {
            sc.iter_bindings_in(x).for_each(|y| captures.insert(y));
            s = sc.scope_parent_id(x);
        }
    }
    let mut tot = Ensemble(vec![false; sc.symbols_len()]);
    for (s, fin) in d.l {
        let sc_ = sc.symbol_scope_id(s);
        if captures.contains(&s) || d.aiguillages.contains(&sc_) || sc.get_resolved_reference_ids(s).iter().any(|r| d.lues.get(r.index()).is_some_and(|&p| p < fin)) {
            tot.insert(s);
        }
    }
    for (lus, apres) in d.defauts {
        for r in lus {
            if let Some(s) = sc.get_reference(r).symbol_id().filter(|s| apres.contains(s)) {
                tot.insert(s);
            }
        }
    }
    for (s, debut) in d.classes {
        if sc.get_resolved_reference_ids(s).iter().any(|r| d.lues.get(r.index()).is_some_and(|&p| p < debut)) {
            tot.insert(s);
        }
    }
    let terminaux = g.appels_terminaux() || terminaux::demandes(&prog.directives);
    let mut c = Comp { terminaux, sc, g, p: Programme { fonctions: vec![], noms: vec![], non_geres: vec![], declare: vec![] }, lieux: Table(vec![None; sc.symbols_len()]), captures, tot, c: vec![], noms: FxHashMap::default(), src, decalage, etiquette: None, soi: Default::default(), figes: vec![], restes: (0, 0), chaines: vec![], classes: vec![], eval: cx.clone(), en_eval: eval.is_some(), cible: None, extra: 0, champs: false, avec: vec![], infos: Default::default(), avecs: vec![], externes: Default::default(), longues: longues.to_vec(), trop_longues: vec![], annexe, adresse: module.as_ref().map_or(String::new(), |m| m.0.clone()) };
    c.p.fonctions.push(vide("", (0, src.len() as u32)));
    let niveaux = eval.and_then(|e| e.externes.iter().map(|x| x.1 + 1).max()).unwrap_or(0);
    c.ouvrir("", 0, niveaux, (0, src.len() as u32));
    c.h().long = longues.contains(&0);
    for (nom, remonte, rang) in eval.iter().flat_map(|e| &e.externes) {
        c.externes.entry(nom.clone()).or_insert((niveaux - remonte, *rang));
    }
    if eval.is_some() {
        let p = c.externes.iter().filter_map(|(n, &(niveau, rang))| Some((n.strip_prefix('#')?.to_string(), Prive::Ctx(niveau, rang), None))).collect();
        c.classes.push(p);
    }
    if let Some(m) = module {
        let fait = c.module(prog, &mut m.1);
        trop.append(&mut c.trop_longues);
        fait.map_err(|e| if e.contains("SyntaxError") { e } else { format!("non géré : {e}") })?;
        let f = c.c.pop().unwrap().f;
        c.p.fonctions[0] = f;
        return Ok(c.p);
    }
    for (remonte, rang, variables) in eval.iter().flat_map(|e| &e.avecs) {
        c.avec.push((Lieu::Ctx(niveaux - remonte, *rang), None, *variables));
    }
    c.infos.extend(eval.iter().flat_map(|e| &e.infos).map(|(n, d, p)| (n.clone(), (*d, *p))));
    // Un eval direct non strict, dans une fonction, déclare ses `var` dans l'objet de variables de celle-ci.
    let objet_var = c.avec.iter().rev().find(|x| x.2).map(|x| x.0).filter(|_| cx.locale);
    let mut a_declarer = vec![];
    // Déclarations du script : globales.
    let racine = sc.root_scope_id();
    // Celles d'un eval strict sont à lui ; ses `let` et ses classes, toujours.
    let strict = sc.scope_flags(racine).is_strict_mode();
    let prive = eval.is_some() && strict;
    // Fonctions déclarées au premier niveau : elles reprennent la propriété globale.
    let hautes: FxHashSet<SymbolId> = prog.body.iter().filter_map(|s| match s {
        Statement::FunctionDeclaration(f) => f.id.as_ref().and_then(|i| i.symbol_id.get()),
        _ => None,
    }).collect();
    for sy in sc.symbol_ids() {
        if sc.symbol_scope_id(sy) == racine && !prive {
            if eval.is_some() && sc.symbol_flags(sy).is_block_scoped() {
                continue;
            }
            let nom = sc.symbol_name(sy);
            if !strict && !sc.symbol_flags(sy).is_block_scoped() && eval.is_some_and(|e| e.lexicales.iter().any(|x| x == nom)) {
                return Err(format!("SyntaxError: {nom} est déjà déclaré"));
            }
            if let Some(o) = objet_var {
                let dehors = match c.externes.get(nom) {
                    Some(&(n, i)) if c.infos.get(nom).is_some_and(|x| x.1) => {
                        c.lieux.insert(sy, Lieu::Ctx(n, i));
                        continue;
                    }
                    Some(&(n, i)) => Lieu::Ctx(n, i),
                    None => Lieu::Global(c.g.index(nom)),
                };
                c.avecs.push((nom.to_string(), vec![(o, true)], dehors));
                c.lieux.insert(sy, Lieu::Avec(c.avecs.len() as u32 - 1));
                a_declarer.push((o, nom.to_string()));
                continue;
            }
            if !c.externes.is_empty() {
                if let Some(&(n, i)) = c.externes.get(nom) {
                    c.lieux.insert(sy, Lieu::Ctx(n, i));
                    continue;
                }
            }
            let i = c.g.index(sc.symbol_name(sy));
            c.lieux.insert(sy, Lieu::Global(i));
            if eval.is_some() && !sc.symbol_flags(sy).is_block_scoped() {
                c.p.declare.push((nom.to_string(), hautes.contains(&sy)));
            }
            if !sc.symbol_flags(sy).is_block_scoped() {
                // Déclarée par un script : non configurable. Par un `eval` : effaçable.
                c.emet32(Op::GlobalVar, u16::from(eval.is_none()) | if hautes.contains(&sy) { 2 } else { 0 }, i);
            }
        }
    }
    if !sc.scope_flags(sc.root_scope_id()).is_strict_mode() {
        c.h().f.drapeaux |= F_LAXE;
    }
    if eval.is_some() {
        if cx.fonction {
            let t = c.reg();
            c.emet(Op::CibleEval, t, 0, 0);
            c.cible = Some(t);
        }
        for (o, nom) in a_declarer {
            let sauve = c.h().libre;
            let o = c.lire(o, None);
            let k = c.texte(None, &nom);
            let t = c.reg();
            c.emet(Op::Dans, t, k, o);
            let j = c.emet(Op::SautV, t, 0, 0);
            c.imm(Some(t), INDEF);
            c.emet(Op::DefinirEl, o, k, t);
            c.poser(vec![j])?;
            c.h().libre = sauve;
        }
        // Une chaîne du prologue (`eval('"x"')`) est aussi une valeur.
        let r = match prog.directives.last().filter(|d| d.directive != "use strict") {
            Some(d) => c.texte_js(None, &d.expression.value),
            None => c.imm(None, INDEF),
        };
        c.declarer(Some(racine), &[]);
        c.h().valeur = Some(r);
        let fait = c.corps(&prog.body);
        trop.append(&mut c.trop_longues);
        fait.map_err(|e| format!("non géré : {e}"))?;
        c.emet(Op::Rendre, r, 0, 0);
    }
    // Valeur du script : celle de sa dernière expression.
    let corps = if eval.is_some() { &prog.body[..0] } else { &prog.body[..] };
    let fin = match corps.split_last() {
        Some((Statement::ExpressionStatement(e), l)) if !prog.body.iter().any(|s| matches!(s, Statement::FunctionDeclaration(_))) => {
            c.corps(l).map_err(|e| format!("non géré : {e}"))?;
            Some(e)
        }
        _ => {
            if let (true, None, Some(d)) = (eval.is_none(), prog.body.first(), prog.directives.last().filter(|d| d.directive != "use strict")) {
                let r = c.texte_js(None, &d.expression.value);
                c.emet(Op::Rendre, r, 0, 0);
            }
            c.corps(corps).map_err(|e| format!("non géré : {e}"))?;
            None
        }
    };
    if let Some(e) = fin {
        let r = c.expr(&e.expression).map_err(|e| format!("non géré : {e}"))?;
        c.emet(Op::Rendre, r, 0, 0);
    }
    c.emet(Op::RendreIndef, 0, 0, 0);
    let f = c.c.pop().unwrap().f;
    c.p.fonctions[0] = f;
    trop.append(&mut c.trop_longues);
    Ok(c.p)
}
fn vide(nom: &str, source: (u32, u32)) -> Fonction {
    Fonction { ins: vec![], consts: vec![], caches: vec![], registres: 1, params: 0, longueur: 0, drapeaux: 0, nom: nom.into(), source }
}

/// Un `await` hors de toute fonction.
struct AttendHaut(bool);
impl<'a> Visit<'a> for AttendHaut {
    fn visit_await_expression(&mut self, _: &AwaitExpression<'a>) {
        self.0 = true;
    }
    fn visit_for_of_statement(&mut self, e: &ForOfStatement<'a>) {
        self.0 |= e.r#await;
        walk::walk_for_of_statement(self, e)
    }
    fn visit_variable_declaration(&mut self, v: &VariableDeclaration<'a>) {
        self.0 |= v.kind == VariableDeclarationKind::AwaitUsing;
        walk::walk_variable_declaration(self, v)
    }
    fn visit_function(&mut self, _: &Function<'a>, _: oxc_syntax::scope::ScopeFlags) {}
    fn visit_arrow_function_expression(&mut self, _: &ArrowFunctionExpression<'a>) {}
}
/// Toutes les références d'une expression.
struct Usages(Vec<ReferenceId>);
impl<'a> Visit<'a> for Usages {
    fn visit_identifier_reference(&mut self, i: &IdentifierReference<'a>) {
        self.0.extend(i.reference_id.get());
    }
}
/// Un `eval(…)` écrit dans cette fonction même.
struct EvalDirect(bool);
impl<'a> Visit<'a> for EvalDirect {
    fn visit_call_expression(&mut self, c: &CallExpression<'a>) {
        self.0 |= matches!(&c.callee, Expression::Identifier(i) if i.name == "eval");
        walk::walk_call_expression(self, c);
    }
    fn visit_function(&mut self, _: &Function<'a>, _: oxc_syntax::scope::ScopeFlags) {}
    fn visit_arrow_function_expression(&mut self, _: &ArrowFunctionExpression<'a>) {}
}
/// `arguments` et `super()` écrits hors de toute fonction à part entière.
#[derive(Default)]
struct Interdits {
    arguments: bool,
    super_appel: bool,
}
impl<'a> Visit<'a> for Interdits {
    fn visit_identifier_reference(&mut self, i: &IdentifierReference<'a>) {
        self.arguments |= i.name == "arguments";
    }
    fn visit_call_expression(&mut self, c: &CallExpression<'a>) {
        self.super_appel |= matches!(c.callee, Expression::Super(_));
        walk::walk_call_expression(self, c);
    }
    fn visit_function(&mut self, _: &Function<'a>, _: oxc_syntax::scope::ScopeFlags) {}
}
/// Variables de bloc, avec la fin de leur déclaration.
#[derive(Default)]
struct Declarations {
    l: Vec<(SymbolId, u32)>,
    /// Classes déclarées, avec leur début : seul un usage écrit avant les surveille (leurs champs
    /// statiques les nomment pendant la déclaration).
    classes: Vec<(SymbolId, u32)>,
    /// Appels écrits `eval(…)`.
    evals: Vec<ReferenceId>,
    aiguillages: FxHashSet<ScopeId>,
    /// Usages dans un paramètre par défaut, avec les paramètres pas encore initialisés à cet endroit.
    defauts: Vec<(Vec<ReferenceId>, Vec<SymbolId>)>,
    /// Usages rencontrés dans le paramètre en cours de visite.
    dans_param: Option<Vec<ReferenceId>>,
    /// Position de chaque usage.
    lues: Vec<u32>,
    /// Usages dans un initialiseur de champ ou un bloc statique, qui sont compilés en fonctions.
    champs: FxHashSet<ReferenceId>,
    dans_champ: u32,
}
impl<'a> Visit<'a> for Declarations {
    fn visit_identifier_reference(&mut self, i: &IdentifierReference<'a>) {
        if let Some(r) = i.reference_id.get() {
            if r.index() >= self.lues.len() {
                self.lues.resize(r.index() + 1, u32::MAX)
            }
            self.lues[r.index()] = i.span.start;
        }
        if let Some(l) = &mut self.dans_param {
            l.extend(i.reference_id.get());
        }
        if self.dans_champ > 0 {
            self.champs.extend(i.reference_id.get());
        }
    }
    fn visit_class(&mut self, c: &Class<'a>) {
        if c.is_declaration() {
            self.classes.extend(c.id.as_ref().and_then(|i| i.symbol_id.get()).map(|s| (s, c.span.start)));
        }
        walk::walk_class(self, c);
    }
    fn visit_call_expression(&mut self, c: &CallExpression<'a>) {
        if let Expression::Identifier(i) = c.callee.without_parentheses() {
            if i.name == "eval" {
                self.evals.extend(i.reference_id.get());
            }
        }
        walk::walk_call_expression(self, c);
    }
    fn visit_formal_parameters(&mut self, p: &FormalParameters<'a>) {
        let defauts = p.items.iter().any(|x| x.initializer.is_some() || !matches!(x.pattern, BindingPattern::BindingIdentifier(_)));
        if !defauts {
            return walk::walk_formal_parameters(self, p);
        }
        for (i, x) in p.items.iter().enumerate() {
            let avant = self.dans_param.replace(vec![]);
            walk::walk_formal_parameter(self, x);
            let lus = std::mem::replace(&mut self.dans_param, avant).unwrap();
            if !lus.is_empty() {
                let mut apres: Vec<SymbolId> = p.items[i..].iter().flat_map(|x| x.pattern.get_binding_identifiers()).filter_map(|b| b.symbol_id.get()).collect();
                apres.extend(p.rest.iter().flat_map(|r| r.rest.argument.get_binding_identifiers()).filter_map(|b| b.symbol_id.get()));
                if let Some(l) = &mut self.dans_param {
                    l.extend(&lus);
                }
                self.defauts.push((lus, apres));
            }
        }
        if let Some(r) = &p.rest {
            self.visit_binding_rest_element(&r.rest);
        }
    }
    fn visit_property_definition(&mut self, p: &PropertyDefinition<'a>) {
        self.visit_property_key(&p.key);
        self.dans_champ += 1;
        if let Some(v) = &p.value {
            self.visit_expression(v);
        }
        self.dans_champ -= 1;
    }
    fn visit_static_block(&mut self, b: &StaticBlock<'a>) {
        self.dans_champ += 1;
        walk::walk_static_block(self, b);
        self.dans_champ -= 1;
    }
    fn visit_variable_declaration(&mut self, v: &VariableDeclaration<'a>) {
        if !v.kind.is_var() {
            for d in &v.declarations {
                for b in d.id.get_binding_identifiers() {
                    self.l.extend(b.symbol_id.get().map(|s| (s, d.span.end)));
                }
            }
        }
        walk::walk_variable_declaration(self, v);
    }
    fn visit_switch_statement(&mut self, s: &SwitchStatement<'a>) {
        self.aiguillages.extend(s.scope_id.get());
        walk::walk_switch_statement(self, s);
    }
}

/// L'expression peut-elle affecter une variable locale (hors fonctions internes) ?
#[derive(Default)]
struct Affecte(bool);
impl<'a> Visit<'a> for Affecte {
    fn visit_assignment_expression(&mut self, _: &AssignmentExpression<'a>) {
        self.0 = true
    }
    fn visit_update_expression(&mut self, _: &UpdateExpression<'a>) {
        self.0 = true
    }
    fn visit_function(&mut self, _: &Function<'a>, _: oxc_syntax::scope::ScopeFlags) {}
    fn visit_arrow_function_expression(&mut self, _: &ArrowFunctionExpression<'a>) {}
}
fn affecte(e: &Expression) -> bool {
    if matches!(e, Expression::Identifier(_) | Expression::NumericLiteral(_) | Expression::StringLiteral(_) | Expression::NullLiteral(_) | Expression::BooleanLiteral(_) | Expression::ThisExpression(_)) {
        return false;
    }
    let mut a = Affecte::default();
    walk::walk_expression(&mut a, e);
    a.0 || matches!(e, Expression::AssignmentExpression(_) | Expression::UpdateExpression(_))
}

pub type ProgrammeRef<'a> = &'a Programme;
pub const TYPES: [&str; 8] = ["undefined", "object", "boolean", "number", "string", "symbol", "function", "bigint"];

impl<'a> Comp<'a, '_> {
    // ---- cadre ----
    fn ouvrir(&mut self, nom: &str, params: u16, ctx: u16, source: (u32, u32)) {
        let mut f = vide(nom, (source.0 + self.decalage, source.1 + self.decalage));
        f.params = params;
        f.registres = params + 1;
        self.c.push(Cadre { finals: vec![], ressource: 0, f, libre: params + 1, cible: 0, ctx, boucles: vec![], essais: 0, arguments: None, locaux: vec![], constantes: FxHashMap::default(), partages: Default::default(), gen: false, asy: false, fleche: false, derive: false, champ: false, en_params: false, params_arguments: false, noms_params: vec![], nouv_cible: None, ceci: None, valeur: None, long: self.longues.contains(&source.0) });
    }
    fn h(&mut self) -> &mut Cadre<'a> {
        self.c.last_mut().unwrap()
    }
    fn reg(&mut self) -> Rg {
        let c = self.h();
        let r = c.libre;
        c.libre += 1;
        c.f.registres = c.f.registres.max(c.libre);
        r
    }
    fn emet(&mut self, op: Op, a: u16, b: u16, c: u16) -> usize {
        let h = self.h();
        if h.long && saute(op) {
            // Condition vraie : sur le saut long ; fausse : par-dessus lui.
            h.f.ins.extend([ins(op, a, b, 1), ins32(Op::Saut, 0, 1), ins32(Op::Saut, 0, 0)]);
            return h.f.ins.len() - 1;
        }
        // Deux copies vers des registres voisins (arguments d'un appel) : une seule instruction.
        if op == Op::Copie && h.f.ins.len() > h.cible {
            let x = h.f.ins.last_mut().unwrap();
            if *x as u16 == Op::Copie as u16 && a > 0 && (*x >> 16) as u16 == a - 1 {
                *x = ins(Op::Copie2, a - 1, (*x >> 32) as u16, b);
                return h.f.ins.len() - 1;
            }
        }
        h.f.ins.push(ins(op, a, b, c));
        h.f.ins.len() - 1
    }
    fn emet32(&mut self, op: Op, a: u16, x: u32) -> usize {
        let f = &mut self.h().f;
        f.ins.push(ins32(op, a, x));
        f.ins.len() - 1
    }
    fn ici(&mut self) -> usize {
        let h = self.h();
        h.cible = h.f.ins.len();
        h.cible
    }
    /// Fait arriver le saut `i` à l'instruction `la` (relatif à l'instruction suivante).
    fn viser(&mut self, i: usize, la: usize) -> E {
        let d = la as i64 - i as i64 - 1;
        let f = &mut self.h().f;
        let x = f.ins[i];
        let op = x as u16;
        if op == Op::Saut as u16 || op == Op::Essayer as u16 {
            f.ins[i] = x & 0xffff_ffff | (d as i32 as u32 as u64) << 32;
        } else {
            if d.abs() > 32000 {
                return Err("fonction trop longue".into());
            }
            f.ins[i] = x & 0xffff_ffff_ffff | (d as i16 as u16 as u64) << 48;
        }
        Ok(())
    }
    fn poser(&mut self, l: Vec<usize>) -> E {
        let la = self.ici();
        l.into_iter().try_for_each(|i| self.viser(i, la))
    }
    fn constante(&mut self, k: Constante) -> u32 {
        if let Constante::Texte(s) = &k {
            if let Some(&i) = self.h().constantes.get(s) {
                return i;
            }
        }
        let c = self.h();
        let i = c.f.consts.len() as u32;
        if let Constante::Texte(s) = &k {
            c.constantes.insert(s.clone(), i);
        }
        c.f.consts.push(k);
        i
    }
    fn cache(&mut self, nom: &str, usage: Usage) -> E<u16> {
        let n = match self.noms.get(nom) {
            Some(&n) => n,
            None => {
                let n = self.p.noms.len() as u32;
                self.p.noms.push(nom.into());
                self.noms.insert(nom.into(), n);
                n
            }
        };
        let c = self.h();
        let partage = c.f.caches.len() >= PARTAGE && usage != Usage::Litteral;
        if partage {
            if let Some(&i) = c.partages.get(&(n, usage)) {
                return Ok(i);
            }
        }
        let i = u16::try_from(c.f.caches.len()).map_err(|_| "trop de propriétés")?;
        c.f.caches.push(n);
        if partage {
            c.partages.insert((n, usage), i);
        }
        Ok(i)
    }
    fn texte(&mut self, d: Option<Rg>, s: &str) -> Rg {
        let k = self.constante(Constante::Texte(s.into()));
        let d = d.unwrap_or_else(|| self.reg());
        self.emet32(Op::Const, d, k);
        d
    }
    fn texte_js(&mut self, d: Option<Rg>, s: &oxc_str::JSStr<'a>) -> Rg {
        if let Some(s) = s.as_str() {
            return self.texte(d, &vrai(s));
        }
        let k = self.constante(Constante::Texte16(s.encode_utf16().collect()));
        let d = d.unwrap_or_else(|| self.reg());
        self.emet32(Op::Const, d, k);
        d
    }
    fn imm(&mut self, d: Option<Rg>, v: u32) -> Rg {
        let d = d.unwrap_or_else(|| self.reg());
        self.emet32(Op::Imm, d, v);
        d
    }

    // ---- variables ----
    fn lire(&mut self, l: Lieu, d: Option<Rg>) -> Rg {
        match l {
            Lieu::Reg(r) => match d {
                Some(d) if d != r => {
                    self.emet(Op::Copie, d, r, 0);
                    d
                }
                _ => r,
            },
            Lieu::Ctx(n, i) => {
                let d = d.unwrap_or_else(|| self.reg());
                let p = self.h().ctx - n;
                self.emet(Op::LireCtx, d, p, i);
                d
            }
            Lieu::Global(i) => {
                let d = d.unwrap_or_else(|| self.reg());
                self.emet32(Op::LireGlobal, d, i);
                d
            }
            Lieu::Import(n, i) => {
                let d = d.unwrap_or_else(|| self.reg());
                let p = self.h().ctx - n;
                self.emet(Op::LireCtx, d, p, 0);
                self.emet(Op::LireImport, d, d, i);
                d
            }
            Lieu::Avec(n) => {
                let d = d.unwrap_or_else(|| self.reg());
                self.par_avec(n, |s, o, k, _| {
                    let _ = s.lire_membre(d, o, k);
                }, |s, l| {
                    s.lire(l, Some(d));
                });
                d
            }
        }
    }
    fn ecrire(&mut self, l: Lieu, r: Rg) {
        match l {
            Lieu::Avec(n) => self.par_avec(n, |s, o, k, _| {
                let _ = s.ecrire_membre(o, k, r);
            }, |s, l| {
                if let Lieu::Global(n) = l {
                    if s.h().f.drapeaux & F_LAXE == 0 {
                        s.emet32(Op::VerifGlobal, 0, n);
                    }
                }
                s.ecrire(l, r)
            }),
            Lieu::Reg(x) if x == r => {}
            Lieu::Reg(x) => {
                self.emet(Op::Copie, x, r, 0);
            }
            Lieu::Ctx(n, i) => {
                let p = self.h().ctx - n;
                self.emet(Op::EcrireCtx, r, p, i);
            }
            Lieu::Global(i) => {
                self.emet32(Op::EcrireGlobal, r, i);
            }
            Lieu::Import(..) => {
                self.emet(Op::ConstErreur, 0, 0, 0);
            }
        }
    }
    fn lieu(&mut self, i: &IdentifierReference) -> E<Lieu> {
        let s = i.reference_id.get().and_then(|r| self.sc.get_reference(r).symbol_id());
        match s {
            Some(s) => self.lieux.get(&s).copied().ok_or_else(|| format!("variable {} inconnue", i.name)),
            // Sans déclaration, `arguments` est celui de la fonction, ou de celle qui entoure une fléchée.
            None if i.name == "arguments" && self.c.iter().rev().find(|c| !c.fleche).and_then(|c| c.arguments).is_some() => Ok(self.c.iter().rev().find(|c| !c.fleche).and_then(|c| c.arguments).unwrap()),
            None => Ok(match self.externes.get(i.name.as_str()) {
                Some(&(n, r)) => Lieu::Ctx(n, r),
                None => Lieu::Global(self.g.index(&i.name)),
            }),
        }
        .map(|l| self.avec_de(&i.name, s, l))
    }
    /// Les `with` ouverts entre l'usage et la déclaration passent d'abord.
    fn avec_de(&mut self, nom: &str, s: Option<SymbolId>, l: Lieu) -> Lieu {
        let mut o = vec![];
        let mut herites = match s {
            // Déclaré par le code évalué lui-même : rien d'hérité ne passe devant.
            Some(_) => 0,
            None => self.infos.get(nom).map_or(if self.externes.contains_key(nom) { 0 } else { u16::MAX }, |x| x.0),
        };
        for &(ou, portee, variables) in self.avec.iter().rev() {
            match portee {
                Some(portee) => {
                    let mut x = s.map(|s| self.sc.symbol_scope_id(s));
                    while x.is_some() && x != Some(portee) {
                        x = self.sc.scope_parent_id(x.unwrap());
                    }
                    if x.is_some() {
                        break;
                    }
                }
                None if herites == 0 => break,
                None => herites -= 1,
            }
            o.push((ou, variables));
        }
        if o.is_empty() {
            return l;
        }
        self.avecs.push((nom.to_string(), o, l));
        Lieu::Avec(self.avecs.len() as u32 - 1)
    }
    /// Cherche le nom dans les `with` : `trouve(self, objet, nom)` s'il y est, sinon `sinon`.
    fn par_avec(&mut self, n: u32, trouve: impl Fn(&mut Self, Rg, &Cle, bool), sinon: impl FnOnce(&mut Self, Lieu)) {
        let (nom, o, l) = self.avecs[n as usize].clone();
        let mut fins = vec![];
        for (x, variables) in o {
            let sauve = self.h().libre;
            let o = self.reg();
            self.lire(x, Some(o));
            let k = self.texte(None, &nom);
            self.emet(Op::DansAvec, k, k, o);
            let j = self.emet(Op::SautF, k, 0, 0);
            trouve(self, o, &Cle::Nom(nom.clone()), variables);
            fins.push(self.emet(Op::Saut, 0, 0, 0));
            let _ = self.poser(vec![j]);
            self.h().libre = sauve;
        }
        sinon(self, l);
        let _ = self.poser(fins);
    }
    fn surveillee(&self, i: &IdentifierReference) -> bool {
        match i.reference_id.get().and_then(|r| self.sc.get_reference(r).symbol_id()) {
            Some(s) => self.tot.contains(&s),
            // Variable de l'appelant d'un eval : peut-être pas encore initialisée.
            None => self.externes.contains_key(i.name.as_str()),
        }
    }
    fn controler(&mut self, i: &IdentifierReference, l: Lieu) {
        // Les globales sont contrôlées à chaque lecture par `LireGlobal`.
        if !matches!(l, Lieu::Global(_)) && self.surveillee(i) {
            let sauve = self.h().libre;
            let r = self.lire(l, None);
            let x = self.h().f.ins.last_mut().unwrap();
            if matches!(l, Lieu::Ctx(..)) && *x as u16 == Op::LireCtx as u16 {
                *x = *x & !0xffff | Op::LireCtxV as u64;
            } else {
                self.emet(Op::Verifier, r, 0, 0);
            }
            self.h().libre = sauve;
        }
    }
    /// Place les variables déclarées dans `s`. Rend vrai si un contexte a été ouvert.
    fn declarer(&mut self, s: Option<ScopeId>, sauf: &[SymbolId]) -> bool {
        let Some(s) = s else { return false };
        let mut l: Vec<SymbolId> = self.sc.iter_bindings_in(s).filter(|x| !sauf.contains(x) && !self.lieux.contains_key(x)).collect();
        l.sort();
        l.dedup();
        let cap: Vec<SymbolId> = l.iter().copied().filter(|x| self.captures.contains(x)).collect();
        for x in l {
            if !self.captures.contains(&x) {
                // Les registres sont vidés à l'entrée de la fonction ; `let x;` réinitialise lui-même.
                let r = self.reg();
                self.local(x, r);
                if self.tot.contains(&x) {
                    self.imm(Some(r), TROU);
                }
            }
        }
        if cap.is_empty() {
            return false;
        }
        self.emet32(Op::OuvrirCtx, 0, cap.len() as u32);
        self.h().ctx += 1;
        let n = self.h().ctx;
        cap.iter().enumerate().for_each(|(i, &x)| {
            self.lieux.insert(x, Lieu::Ctx(n, i as u16));
        });
        let l: Vec<u16> = cap.iter().enumerate().filter(|x| self.tot.contains(x.1)).map(|x| x.0 as u16).collect();
        if !l.is_empty() {
            let r = self.imm(None, TROU);
            for i in l {
                self.emet(Op::EcrireCtx, r, 0, i);
            }
        }
        true
    }
    fn fermer(&mut self, ouvert: bool) {
        if ouvert {
            self.emet(Op::FermerCtx, 1, 0, 0);
            self.h().ctx -= 1;
        }
    }

    // ---- fonctions ----
    fn fonction(&mut self, nom: &str, scope: ScopeId, params: &'a FormalParameters<'a>, corps: &'a [Statement<'a>], expr: Option<&'a Expression<'a>>, fleche: bool, propre: Option<SymbolId>, span: oxc_span::Span, genre: (bool, bool), d: Option<Rg>) -> E<Rg> {
        let (extra, champs) = (std::mem::take(&mut self.extra), std::mem::take(&mut self.champs));
        let chaines = std::mem::take(&mut self.chaines);
        let num = self.p.fonctions.len();
        self.p.fonctions.push(vide(nom, (span.start, span.end)));
        let ctx = self.h().ctx;
        let ceci = if fleche { Some(()) } else { None };
        let n = params.items.len() as u16;
        self.ouvrir(nom, n + params.rest.is_some() as u16, ctx, (span.start, span.end));
        let h = self.h();
        (h.gen, h.asy, h.fleche, h.derive) = (genre.0, genre.1, fleche, extra & F_DERIVE != 0);
        h.f.drapeaux = extra | if genre.0 { F_GEN } else { 0 } | if genre.1 { F_ASYNC } else { 0 };
        if !self.sc.scope_flags(scope).is_strict_mode() {
            self.h().f.drapeaux |= F_LAXE;
        }
        if ceci.is_some() {
            let n = self.c.len();
            let (v, nt) = (self.c[n - 2].ceci, self.c[n - 2].nouv_cible);
            self.h().ceci = v;
            if v.is_some() {
                self.h().nouv_cible = nt;
            }
        }
        let r = if n > 250 { Err("trop de paramètres".into()) } else { self.corps_fonction(scope, params, corps, expr, propre, champs) };
        self.chaines = chaines;
        let mut c = self.c.pop().unwrap();
        if let Err(e) = r {
            if e == TROP_LONGUE {
                self.trop_longues.push(span.start);
            }
            self.p.non_geres.push(format!("{nom} : {e}"));
            let k = c.f.consts.len() as u32;
            c.f.consts.push(Constante::Texte(format!("non géré : {e}")));
            c.f.ins = vec![ins32(Op::NonGere, 0, k)];
            c.f.caches.clear();
            c.f.drapeaux |= F_NON_GERE;
        }
        if ceci.is_some() {
            c.f.drapeaux |= F_FLECHE;
        }
        c.f.longueur = params.items.iter().take_while(|p| p.initializer.is_none()).count() as u16;
        self.p.fonctions[num] = c.f;
        let d = d.unwrap_or_else(|| self.reg());
        let k = self.constante(Constante::Fonction(num));
        self.emet32(Op::Fermeture, d, k);
        Ok(d)
    }
    fn corps_fonction(&mut self, scope: ScopeId, params: &'a FormalParameters<'a>, corps: &'a [Statement<'a>], expr: Option<&'a Expression<'a>>, propre: Option<SymbolId>, champs: bool) -> E {
        /// `arguments` : lu directement, lu depuis une fléchée.
        struct Args(bool, bool, u32, bool, bool);
        impl<'a> Visit<'a> for Args {
            fn visit_identifier_reference(&mut self, i: &IdentifierReference<'a>) {
                if i.name == "arguments" {
                    self.0 = true;
                    self.1 |= self.2 > 0;
                }
                // Le code évalué peut le lire : il vit dans un contexte.
                if i.name == "eval" {
                    (self.0, self.1) = (true, true);
                    self.3 |= self.2 > 0;
                }
            }
            fn visit_new_target(&mut self, _: &oxc_ast::ast::NewTarget) {
                self.3 |= self.2 > 0;
            }
            fn visit_this_expression(&mut self, _: &oxc_ast::ast::ThisExpression) {
                self.4 |= self.2 > 0;
            }
            fn visit_super(&mut self, _: &oxc_ast::ast::Super) {
                self.4 |= self.2 > 0;
            }
            fn visit_function(&mut self, _: &Function<'a>, _: oxc_syntax::scope::ScopeFlags) {}
            fn visit_arrow_function_expression(&mut self, f: &ArrowFunctionExpression<'a>) {
                self.2 += 1;
                walk::walk_arrow_function_expression(self, f);
                self.2 -= 1;
            }
        }
        let (fleche, gen, asy) = (self.h().fleche, self.h().gen, self.h().asy);
        let mut args = None;
        let mut partage = false;
        if !fleche {
            let mut va = Args(false, false, 0, false, false);
            corps.iter().for_each(|s| va.visit_statement(s));
            va.visit_formal_parameters(params);
            if let Some(e) = expr {
                va.visit_expression(e);
            }
            if va.4 && self.h().derive {
                self.emet32(Op::OuvrirCtx, 0, 2);
                self.h().ctx += 1;
                let (t, f) = (Lieu::Ctx(self.h().ctx, 0), Lieu::Ctx(self.h().ctx, 1));
                let r = self.imm(None, TROU);
                self.ecrire(t, r);
                self.emet(Op::CeCadre, r, 0, 0);
                self.ecrire(f, r);
                self.h().ceci = Some((t, f));
            }
            if va.3 || va.4 && self.h().derive {
                // Une fléchée lit le `new.target` d'ici : il vit dans un contexte.
                let r = self.reg();
                self.emet(Op::NouvCible, r, 0, 0);
                self.emet32(Op::OuvrirCtx, 0, 1);
                self.h().ctx += 1;
                let l = Lieu::Ctx(self.h().ctx, 0);
                self.ecrire(l, r);
                self.h().nouv_cible = Some(l);
            }
            if va.0 {
                self.h().f.drapeaux |= F_ARGUMENTS;
                let r = self.reg();
                let nomme = self.src.contains("callee");
                self.emet(Op::Arguments, r, 0, nomme as u16);
                args = Some(r);
                partage = va.1;
            }
        }
        self.h().arguments = args.map(Lieu::Reg);
        if params.rest.is_some() {
            self.h().f.drapeaux |= F_RESTE;
            let r = params.items.len() as u16;
            self.emet(Op::Reste, r + 1, r, 0);
        }
        // Fonction asynchrone : toute erreur, paramètres compris, rejette la promesse.
        let mut garde = None;
        if asy && !gen {
            self.emet(Op::AsyncDebut, 0, 0, 0);
            garde = Some(self.emet(Op::Essayer, 0, 0, 0));
            self.h().essais += 1;
        }
        if partage {
            self.emet32(Op::OuvrirCtx, 0, 1);
            self.h().ctx += 1;
            let l = Lieu::Ctx(self.h().ctx, 0);
            self.ecrire(l, args.unwrap());
            self.h().arguments = Some(l);
        }
        // Paramètres : en registre, recopiés dans le contexte s'ils sont capturés.
        let mut simples = vec![];
        for (i, p) in params.items.iter().enumerate() {
            if let BindingPattern::BindingIdentifier(b) = &p.pattern {
                simples.push((b.symbol_id.get().unwrap(), i as u16 + 1));
            }
        }
        if let Some(r) = &params.rest {
            if let BindingPattern::BindingIdentifier(b) = &r.rest.argument {
                simples.push((b.symbol_id.get().unwrap(), params.items.len() as u16 + 1));
            }
        }
        for &(s, r) in &simples {
            if !self.captures.contains(&s) && !self.tot.contains(&s) {
                self.lieux.insert(s, Lieu::Reg(r));
            }
        }
        self.declarer(Some(scope), &[]);
        for &(s, r) in &simples {
            if self.captures.contains(&s) && !self.tot.contains(&s) {
                let l = self.lieux[&s];
                self.ecrire(l, r);
            }
        }
        if let Some(s) = propre {
            if self.sc.symbol_scope_id(s) == scope || !self.lieux.contains_key(&s) {
                // Nom propre d'une expression de fonction : visible d'elle-même.
                let r = self.reg();
                self.emet(Op::CeCadre, r, 0, 0);
                match self.lieux.get(&s) {
                    Some(&l) => self.ecrire(l, r),
                    None if self.captures.contains(&s) => {
                        self.emet32(Op::OuvrirCtx, 0, 1);
                        self.h().ctx += 1;
                        let l = Lieu::Ctx(self.h().ctx, 0);
                        self.lieux.insert(s, l);
                        self.ecrire(l, r);
                    }
                    None => self.local(s, r),
                }
            }
        }
        self.h().en_params = true;
        self.h().params_arguments = simples.iter().any(|x| self.sc.symbol_name(x.0) == "arguments");
        self.h().noms_params = simples.iter().map(|x| self.sc.symbol_name(x.0).to_string()).collect();
        for (i, p) in params.items.iter().enumerate() {
            let r = i as u16 + 1;
            // Lu trop tôt par un défaut : il ne quitte la zone morte qu'ici.
            let tardif = matches!(&p.pattern, BindingPattern::BindingIdentifier(b) if self.tot.contains(&b.symbol_id.get().unwrap()));
            if let Some(e) = &p.initializer {
                let j = self.emet(Op::SautPasIndef, r, 0, 0);
                match &p.pattern {
                    BindingPattern::BindingIdentifier(b) => self.nommer_vers(e, &b.name, r)?,
                    _ => self.vers(e, r)?,
                }
                if let (BindingPattern::BindingIdentifier(b), false) = (&p.pattern, tardif) {
                    let l = self.lieux[&b.symbol_id.get().unwrap()];
                    self.ecrire(l, r);
                }
                self.poser(vec![j])?;
            }
            if let (BindingPattern::BindingIdentifier(b), true) = (&p.pattern, tardif) {
                let l = self.lieux[&b.symbol_id.get().unwrap()];
                self.ecrire(l, r);
            }
            if !matches!(p.pattern, BindingPattern::BindingIdentifier(_)) {
                self.motif(&p.pattern, r)?;
            }
        }
        self.h().en_params = false;
        if let Some(r) = &params.rest {
            if let BindingPattern::BindingIdentifier(b) = &r.rest.argument {
                let s = b.symbol_id.get().unwrap();
                if self.tot.contains(&s) {
                    let l = self.lieux[&s];
                    self.ecrire(l, params.items.len() as u16 + 1);
                }
            }
        }
        if gen {
            self.emet(Op::GenDebut, asy as u16, 0, 0);
            garde = Some(self.emet(Op::Essayer, 0, 0, 0));
            self.h().essais += 1;
        }
        if champs {
            self.emet(Op::Champs, 0, 0, 0);
        }
        let variables = self.h().f.drapeaux & F_LAXE != 0 && {
            let mut v = EvalDirect(false);
            corps.iter().for_each(|s| v.visit_statement(s));
            if let Some(e) = expr {
                v.visit_expression(e);
            }
            v.0
        };
        if variables {
            let r = self.reg();
            let p = self.imm(None, NUL);
            self.emet(Op::NeufObj, r, 0, 0);
            self.emet(Op::Proto, r, p, 0);
            self.emet32(Op::OuvrirCtx, 0, 1);
            self.h().ctx += 1;
            let l = Lieu::Ctx(self.h().ctx, 0);
            self.ecrire(l, r);
            self.avec.push((l, Some(scope), true));
        }
        if let Some(e) = expr {
            if self.en_queue() {
                self.retour_terminal(e)?;
            } else {
                let r = self.expr(e)?;
                self.rendre(Some(r));
            }
        } else {
            self.corps(corps)?;
            self.rendre(None);
        }
        if variables {
            self.avec.pop();
        }
        if let Some(g) = garde {
            self.poser(vec![g])?;
            let r = self.reg();
            self.emet(Op::Attrape, r, 0, 0);
            self.emet(if gen { Op::GenFin } else { Op::AsyncRejeter }, r, 0, 0);
        }
        Ok(())
    }
    fn rendre(&mut self, r: Option<Rg>) {
        if let (Some((t, _)), false) = (self.h().ceci, self.h().fleche) {
            self.lire(t, Some(0));
        }
        let op = match (self.h().gen, self.h().asy) {
            (true, _) => Op::GenRendre,
            (_, true) => Op::AsyncRendre,
            _ => {
                match r {
                    Some(r) => self.emet(Op::Rendre, r, 0, 0),
                    None => self.emet(Op::RendreIndef, 0, 0, 0),
                };
                return;
            }
        };
        let r = r.unwrap_or_else(|| self.imm(None, INDEF));
        self.emet(op, r, 0, 0);
    }
    /// a ← await r
    fn attendre(&mut self, a: Rg, r: Rg) {
        if self.h().gen {
            let t = self.reg();
            self.emet(Op::Emballer, t, r, 0);
            self.emet(Op::Ceder, a, t, 0);
        } else {
            self.emet(Op::Attendre, a, r, 0);
        }
    }
    /// Début d'un bloc d'exception écrit par la page.
    fn attrape(&mut self) -> Rg {
        let r = self.reg();
        self.emet(Op::Attrape, r, 0, 0);
        if self.h().gen {
            self.emet(Op::Relancer, r, 0, 0);
        }
        r
    }
    fn corps(&mut self, l: &'a [Statement<'a>]) -> E {
        for s in l {
            if let Statement::FunctionDeclaration(f) = s {
                let sauve = self.h().libre;
                let i = f.id.as_ref().unwrap();
                let r = self.fn_expr(f, i.name.as_str(), None)?;
                let l = self.lieux[&i.symbol_id.get().unwrap()];
                self.ecrire(l, r);
                self.h().libre = sauve;
            }
        }
        match declarees(l) {
            None => l.iter().try_for_each(|s| self.instr(s)),
            Some(attend) => self.proteger(attend, |c| l.iter().try_for_each(|s| c.instr(s))),
        }
    }
    fn fn_expr(&mut self, f: &'a Function<'a>, nom: &str, d: Option<Rg>) -> E<Rg> {
        let propre = if f.is_expression() { f.id.as_ref().and_then(|i| i.symbol_id.get()) } else { None };
        let propre = propre.filter(|&s| self.sc.get_resolved_references(s).next().is_some());
        self.soi.extend(propre);
        let corps = f.body.as_ref().ok_or("sans corps")?;
        let avant = self.terminaux;
        self.terminaux |= terminaux::demandes(&corps.directives);
        let r = self.fonction(nom, f.scope_id.get().unwrap(), &f.params, &corps.statements, None, false, propre, f.span, (f.generator, f.r#async), d);
        self.terminaux = avant;
        r
    }

    /// Méthode : son texte commence à son nom (ou `async`, `*`, `get`), `static` non compris.
    fn methode(&mut self, f: &'a Function<'a>, nom: &str, span: oxc_span::Span, statique: bool) -> E<Rg> {
        let num = self.p.fonctions.len();
        let r = self.fn_expr(f, nom, None)?;
        let mut t = &self.src[span.start as usize..span.end as usize];
        if statique {
            t = &t["static".len().min(t.len())..];
            loop {
                t = t.trim_start();
                let fin = if t.starts_with("//") { t.find('\n') } else if t.starts_with("/*") { t.find("*/").map(|i| i + 2) } else { None };
                let Some(fin) = fin else { break };
                t = &t[fin..];
            }
        }
        self.p.fonctions[num].source = (span.end - t.len() as u32 + self.decalage, span.end + self.decalage);
        Ok(r)
    }

    // ---- modules ----
    /// Niveau du contexte du module, si l'on compile un module.
    fn niveau_module(&self) -> Option<u16> {
        (!self.adresse.is_empty()).then_some(1)
    }
    fn module(&mut self, prog: &'a Program<'a>, m: &mut Module) -> E {
        let racine = self.sc.root_scope_id();
        let requete = |m: &mut Module, s: &str, w: &Option<oxc_allocator::Box<'a, WithClause<'a>>>, phase: u8| -> E<u32> {
            let mut sorte = String::new();
            let mut vus = vec![];
            for a in w.iter().flat_map(|w| &w.with_entries) {
                let cle = match &a.key {
                    ImportAttributeKey::Identifier(i) => i.name.to_string(),
                    ImportAttributeKey::StringLiteral(s) => s.value.as_str().unwrap_or_default().to_string(),
                };
                if vus.contains(&cle) {
                    return Err("SyntaxError: attribut d'import répété".into());
                }
                if cle != "type" {
                    return Err(format!("SyntaxError: attribut d'import inconnu : {cle}"));
                }
                sorte = a.value.value.as_str().unwrap_or_default().to_string();
                vus.push(cle);
            }
            let r = (s.to_string(), sorte, phase);
            Ok(match m.requetes.iter().position(|x| *x == r) {
                Some(i) => i as u32,
                None => {
                    m.requetes.push(r);
                    m.requetes.len() as u32 - 1
                }
            })
        };
        // Imports d'abord : ils valent dans tout le module.
        let mut importes: FxHashMap<SymbolId, (u32, Option<String>)> = Default::default();
        let mut noms: FxHashSet<String> = Default::default();
        for st in &prog.body {
            let (s, w) = match st {
                Statement::ImportDeclaration(d) => (d.source.value.as_str().unwrap_or_default(), &d.with_clause),
                Statement::ExportFromDeclaration(d) => (d.source.value.as_str().unwrap_or_default(), &d.with_clause),
                Statement::ExportAllDeclaration(d) => (d.source.value.as_str().unwrap_or_default(), &d.with_clause),
                _ => continue,
            };
            let phase = match st {
                Statement::ImportDeclaration(d) => phase_de(d.phase),
                _ => 0,
            };
            let q = requete(m, s, w, phase)?;
            let Statement::ImportDeclaration(d) = st else { continue };
            // Ni `as` ni `from` ne s'écrivent avec des échappements.
            let entre = |a: u32, b: u32| &self.src[a as usize..b as usize];
            let fin = d.specifiers.iter().flatten().last().map(|x| x.span().end);
            if fin.is_some_and(|f| entre(f, d.source.span.start).contains("\\u")) {
                return Err("SyntaxError: mot-clé échappé".into());
            }
            for x in d.specifiers.iter().flatten() {
                if matches!(x, ImportDeclarationSpecifier::ImportSpecifier(x) if x.imported.span() != x.local.span && entre(x.imported.span().end, x.local.span.start).contains("\\u"))
                    || matches!(x, ImportDeclarationSpecifier::ImportNamespaceSpecifier(x) if entre(x.span.start, x.local.span.start).contains("\\u"))
                {
                    return Err("SyntaxError: mot-clé échappé".into());
                }
                let (l, nom) = match x {
                    ImportDeclarationSpecifier::ImportSpecifier(x) => (&x.local, Some(x.imported.name().to_string())),
                    ImportDeclarationSpecifier::ImportDefaultSpecifier(x) => (&x.local, Some("default".to_string())),
                    ImportDeclarationSpecifier::ImportNamespaceSpecifier(x) => (&x.local, None),
                };
                let s = l.symbol_id.get().ok_or("import sans symbole")?;
                if self.lieux.contains_key(&s) || !noms.insert(l.name.to_string()) {
                    return Err(format!("SyntaxError: Identifier '{}' has already been declared", l.name));
                }
                self.lieux.insert(s, Lieu::Import(1, m.imports.len() as u16));
                importes.insert(s, (q, nom.clone()));
                m.imports.push((q, nom));
            }
        }
        // Toutes les variables du premier niveau vivent dans le contexte du module.
        let mut l: Vec<SymbolId> = self.sc.iter_bindings_in(racine).filter(|x| !self.lieux.contains_key(x)).collect();
        l.sort();
        l.dedup();
        if l.len() + CASES_MODULE as usize > u16::MAX as usize {
            return Err("module trop grand".into());
        }
        self.emet32(Op::OuvrirCtx, 0, (l.len() + CASES_MODULE as usize) as u32);
        self.h().ctx += 1;
        let trou = self.imm(None, TROU);
        self.emet(Op::EcrireCtx, trou, 0, 1);
        for (i, &s) in l.iter().enumerate() {
            let rang = CASES_MODULE + i as u16;
            self.lieux.insert(s, Lieu::Ctx(1, rang));
            let f = self.sc.symbol_flags(s);
            if f.is_block_scoped() && !f.is_function() {
                self.tot.insert(s);
                self.emet(Op::EcrireCtx, trou, 0, rang);
            }
        }
        // Exports.
        let rang = |c: &Self, s: SymbolId| match c.lieux.get(&s) {
            Some(&Lieu::Ctx(_, i)) => Ok(i),
            _ => Err("export sans variable".to_string()),
        };
        for st in &prog.body {
            match st {
                Statement::ExportDeclaration(d) => match &d.declaration {
                    Declaration::VariableDeclaration(x) => {
                        let mut ids = vec![];
                        x.declarations.iter().for_each(|x| ids.extend(x.id.get_binding_identifiers()));
                        for i in ids {
                            m.locaux.push((i.name.to_string(), rang(self, i.symbol_id.get().unwrap())?));
                        }
                    }
                    Declaration::FunctionDeclaration(x) => {
                        let i = x.id.as_ref().ok_or("export sans nom")?;
                        m.locaux.push((i.name.to_string(), rang(self, i.symbol_id.get().unwrap())?));
                    }
                    Declaration::ClassDeclaration(x) => {
                        let i = x.id.as_ref().ok_or("export sans nom")?;
                        m.locaux.push((i.name.to_string(), rang(self, i.symbol_id.get().unwrap())?));
                    }
                    _ => return Err("SyntaxError: export inconnu".into()),
                },
                Statement::ExportDefaultDeclaration(d) => {
                    let i = match &d.declaration {
                        ExportDefaultDeclarationKind::FunctionDeclaration(f) => f.id.as_ref(),
                        ExportDefaultDeclarationKind::ClassDeclaration(c) => c.id.as_ref(),
                        _ => None,
                    };
                    let r = match i {
                        Some(i) => rang(self, i.symbol_id.get().unwrap())?,
                        None => 1,
                    };
                    m.locaux.push(("default".into(), r));
                }
                Statement::ExportNamedDeclaration(d) => {
                    for x in &d.specifiers {
                        let nom = x.exported.name().to_string();
                        let s = match &x.local {
                            ModuleExportName::IdentifierReference(i) => i.reference_id.get().and_then(|r| self.sc.get_reference(r).symbol_id()),
                            _ => None,
                        };
                        let s = s.ok_or_else(|| format!("SyntaxError: Export '{}' is not defined", x.local.name()))?;
                        match importes.get(&s) {
                            Some((q, n)) => m.indirects.push((nom, *q, n.clone())),
                            None => m.locaux.push((nom, rang(self, s)?)),
                        }
                    }
                }
                Statement::ExportFromDeclaration(d) => {
                    let q = requete(m, d.source.value.as_str().unwrap_or_default(), &d.with_clause, 0)?;
                    m.indirects.extend(d.specifiers.iter().map(|x| (x.exported.name().to_string(), q, Some(x.local.name().to_string()))));
                }
                Statement::ExportAllDeclaration(d) => {
                    let q = requete(m, d.source.value.as_str().unwrap_or_default(), &d.with_clause, 0)?;
                    match &d.exported {
                        Some(n) => m.indirects.push((n.name().to_string(), q, None)),
                        None => m.etoiles.push(q),
                    }
                }
                _ => {}
            }
        }
        // Fonctions hissées : en place dès la liaison, les cycles peuvent les appeler.
        for st in &prog.body {
            let (f, defaut) = match st {
                Statement::FunctionDeclaration(f) => (f, false),
                Statement::ExportDeclaration(d) => match &d.declaration {
                    Declaration::FunctionDeclaration(f) => (f, false),
                    _ => continue,
                },
                Statement::ExportDefaultDeclaration(d) => match &d.declaration {
                    ExportDefaultDeclarationKind::FunctionDeclaration(f) => (f, true),
                    _ => continue,
                },
                _ => continue,
            };
            let sauve = self.h().libre;
            match &f.id {
                Some(i) => {
                    let r = self.fn_expr(f, i.name.as_str(), None)?;
                    let l = self.lieux[&i.symbol_id.get().unwrap()];
                    self.ecrire(l, r);
                }
                None if defaut => {
                    let r = self.fn_expr(f, "default", None)?;
                    self.ecrire(Lieu::Ctx(1, 1), r);
                }
                None => return Err("SyntaxError: fonction sans nom".into()),
            }
            self.h().libre = sauve;
        }
        // Le corps : une fonction fléchée, asynchrone s'il attend au premier niveau.
        let mut a = AttendHaut(false);
        a.visit_program(prog);
        m.attend = a.0;
        let num = self.p.fonctions.len();
        self.p.fonctions.push(vide("", (prog.span.start, prog.span.end)));
        self.ouvrir("", 0, 1, (prog.span.start, prog.span.end));
        let h = self.h();
        (h.fleche, h.asy) = (true, m.attend);
        h.f.drapeaux = F_FLECHE | if m.attend { F_ASYNC } else { 0 };
        let mut garde = None;
        if m.attend {
            self.emet(Op::AsyncDebut, 0, 0, 0);
            garde = Some(self.emet(Op::Essayer, 0, 0, 0));
            self.h().essais += 1;
        }
        match declarees(&prog.body) {
            None => self.corps_module(prog)?,
            Some(attend) => self.proteger(attend, |c| c.corps_module(prog))?,
        }
        self.rendre(None);
        if let Some(g) = garde {
            self.poser(vec![g])?;
            let r = self.reg();
            self.emet(Op::Attrape, r, 0, 0);
            self.emet(Op::AsyncRejeter, r, 0, 0);
        }
        let f = self.c.pop().unwrap().f;
        self.p.fonctions[num] = f;
        let d = self.reg();
        let k = self.constante(Constante::Fonction(num));
        self.emet32(Op::Fermeture, d, k);
        self.emet(Op::Rendre, d, 0, 0);
        Ok(())
    }
    fn corps_module(&mut self, prog: &'a Program<'a>) -> E {
        for st in &prog.body {
            let sauve = self.h().libre;
            match st {
                Statement::ImportDeclaration(_) | Statement::ExportNamedDeclaration(_) | Statement::ExportFromDeclaration(_) | Statement::ExportAllDeclaration(_) => {}
                Statement::ExportDeclaration(d) => match &d.declaration {
                    Declaration::VariableDeclaration(v) => self.variables(v)?,
                    Declaration::ClassDeclaration(c) => self.declaration_classe(c)?,
                    _ => {}
                },
                Statement::ExportDefaultDeclaration(d) => match &d.declaration {
                    ExportDefaultDeclarationKind::FunctionDeclaration(_) => {}
                    ExportDefaultDeclarationKind::ClassDeclaration(c) if c.id.is_some() => self.declaration_classe(c)?,
                    ExportDefaultDeclarationKind::ClassDeclaration(c) => {
                        let r = self.classe(c, "default")?;
                        self.ecrire(Lieu::Ctx(1, 1), r);
                    }
                    x => {
                        let e = x.as_expression().ok_or("SyntaxError: export par défaut")?;
                        let r = self.nommer(e, "default", None)?;
                        self.ecrire(Lieu::Ctx(1, 1), r);
                    }
                },
                _ => self.instr(st)?,
            }
            // Les variables d'un `var` gardent leur registre.
            if !matches!(st, Statement::VariableDeclaration(_)) {
                self.h().libre = sauve;
            }
        }
        Ok(())
    }
    fn declaration_classe(&mut self, c: &'a Class<'a>) -> E {
        let i = c.id.as_ref().unwrap();
        let r = self.classe(c, i.name.as_str())?;
        let l = self.lieux[&i.symbol_id.get().unwrap()];
        self.ecrire(l, r);
        Ok(())
    }

    // ---- instructions ----
    fn instr(&mut self, s: &'a Statement<'a>) -> E {
        let sauve = self.h().libre;
        let r = self.instr_(s);
        // Les variables déclarées dans ce bloc gardent leur registre.
        if !matches!(s, Statement::VariableDeclaration(_)) {
            self.h().libre = sauve;
        }
        r
    }
    fn instr_(&mut self, s: &'a Statement<'a>) -> E {
        let etiq = self.etiquette.take();
        if let Some(r) = self.h().valeur {
            if matches!(s, Statement::IfStatement(_) | Statement::ForStatement(_) | Statement::ForInStatement(_) | Statement::ForOfStatement(_) | Statement::WhileStatement(_) | Statement::DoWhileStatement(_) | Statement::SwitchStatement(_) | Statement::TryStatement(_) | Statement::WithStatement(_)) {
                self.imm(Some(r), INDEF);
            }
        }
        match s {
            Statement::FunctionDeclaration(f) => {
                if let Some(&v) = self.annexe.get(&f.span.start) {
                    let s = f.id.as_ref().and_then(|i| i.symbol_id.get()).ok_or("fonction sans nom")?;
                    let l = self.lieux[&v];
                    // Une clause d'`if` n'a pas de bloc : la fonction n'existe pas encore.
                    let r = if s == v || !self.lieux.contains_key(&s) { self.fn_expr(f, f.id.as_ref().unwrap().name.as_str(), None)? } else { self.lire(self.lieux[&s], None) };
                    self.ecrire(l, r);
                }
            }
            Statement::EmptyStatement(_) | Statement::DebuggerStatement(_) => {}
            Statement::ExpressionStatement(e) => match self.h().valeur {
                Some(r) => self.vers(&e.expression, r)?,
                None => {
                    self.effet(&e.expression)?;
                }
            },
            Statement::VariableDeclaration(v) => self.variables(v)?,
            Statement::BlockStatement(b) => {
                let o = self.declarer(b.scope_id.get(), &[]);
                self.corps(&b.body)?;
                self.fermer(o);
            }
            Statement::IfStatement(i) => {
                let faux = self.condition(&i.test, false)?;
                self.instr(&i.consequent)?;
                if let Some(a) = &i.alternate {
                    let j = self.emet(Op::Saut, 0, 0, 0);
                    self.poser(faux)?;
                    self.instr(a)?;
                    self.poser(vec![j])?;
                } else {
                    self.poser(faux)?;
                }
            }
            Statement::ReturnStatement(r) => match &r.argument {
                Some(e) if self.en_queue() => self.retour_terminal(e)?,
                Some(e) => {
                    let mut r = self.expr(e)?;
                    if !self.h().finals.is_empty() {
                        let t = self.reg();
                        self.emet(Op::Copie, t, r, 0);
                        r = t;
                        self.finaliser(0)?;
                    }
                    self.rendre(Some(r));
                }
                None => {
                    self.finaliser(0)?;
                    self.rendre(None);
                }
            },
            Statement::ForStatement(f) => {
                let o = self.declarer(f.scope_id.get(), &[]);
                let attend = match &f.init {
                    Some(ForStatementInit::VariableDeclaration(v)) => sorte(v),
                    _ => None,
                };
                match attend {
                    None => self.boucle_for(f, o, etiq)?,
                    Some(attend) => self.proteger(attend, |c| c.boucle_for(f, o, etiq))?,
                }
                self.fermer(o);
            }
            Statement::WhileStatement(w) => {
                let fin = self.condition(&w.test, false)?;
                self.entrer(etiq, true);
                let debut = self.ici();
                self.instr(&w.body)?;
                let b = self.h().boucles.pop().unwrap();
                self.poser(b.reprises)?;
                let l = self.condition(&w.test, true)?;
                l.into_iter().try_for_each(|i| self.viser(i, debut))?;
                self.poser(fin)?;
                self.poser(b.sorties)?;
            }
            Statement::DoWhileStatement(w) => {
                self.entrer(etiq, true);
                let debut = self.ici();
                self.instr(&w.body)?;
                let b = self.h().boucles.pop().unwrap();
                self.poser(b.reprises)?;
                let l = self.condition(&w.test, true)?;
                l.into_iter().try_for_each(|i| self.viser(i, debut))?;
                self.poser(b.sorties)?;
            }
            Statement::ForInStatement(f) => self.pour(etiq, &f.left, &f.right, &f.body, f.scope_id.get(), Op::ClesDebut, Op::ClesSuite)?,
            Statement::ForOfStatement(f) => {
                let (d, s) = if f.r#await { (Op::IterAsync, Op::IterAsyncSuite) } else { (Op::IterDebut, Op::IterSuite) };
                self.pour(etiq, &f.left, &f.right, &f.body, f.scope_id.get(), d, s)?
            }
            Statement::ClassDeclaration(c) => self.declaration_classe(c)?,
            Statement::WithStatement(w) => {
                let o = self.expr(&w.object)?;
                self.emet32(Op::OuvrirCtx, 0, 1);
                self.h().ctx += 1;
                let l = Lieu::Ctx(self.h().ctx, 0);
                self.ecrire(l, o);
                self.avec.push((l, w.scope_id.get(), false));
                self.instr(&w.body)?;
                self.avec.pop();
                self.h().ctx -= 1;
                self.emet(Op::FermerCtx, 1, 0, 0);
            }
            Statement::BreakStatement(b) => self.sortir(b.label.as_ref().map(|l| l.name.as_str()), false)?,
            Statement::ContinueStatement(b) => self.sortir(b.label.as_ref().map(|l| l.name.as_str()), true)?,
            Statement::LabeledStatement(l) => {
                let n = l.label.name.to_string();
                if matches!(l.body, Statement::ForStatement(_) | Statement::WhileStatement(_) | Statement::DoWhileStatement(_) | Statement::ForInStatement(_) | Statement::ForOfStatement(_)) {
                    self.etiquette = Some(n);
                    self.instr_(&l.body)?;
                } else {
                    self.entrer(Some(n), false);
                    self.instr(&l.body)?;
                    let b = self.h().boucles.pop().unwrap();
                    self.poser(b.sorties)?;
                }
            }
            Statement::SwitchStatement(s) => {
                let v = self.expr(&s.discriminant)?;
                let o = self.declarer(s.scope_id.get(), &[]);
                let mut l = vec![];
                let constant = |e: &Expression| immediat(e).is_some() || est_indef(e) || matches!(e, Expression::NullLiteral(_) | Expression::StringLiteral(_));
                let aiguille = (!self.h().long && s.cases.len() > 3 && s.cases.iter().all(|c| c.test.as_ref().is_none_or(constant))).then(|| self.emet(Op::Aiguille, v, 0, 0));
                for c in &s.cases {
                    if let Some(t) = &c.test {
                        let sauve = self.h().libre;
                        l.push(Some(match immediat(t) {
                            Some(x) => self.emet(Op::SautSegI, v, x, 0),
                            None if est_indef(t) => self.emet(Op::SautIndef, v, 0, 0),
                            None if matches!(t, Expression::NullLiteral(_)) => self.emet(Op::SautNul, v, 0, 0),
                            None => {
                                let r = self.expr(t)?;
                                self.emet(Op::SautSeg, v, r, 0)
                            }
                        }));
                        self.h().libre = sauve;
                    } else {
                        l.push(None);
                    }
                }
                let defaut = self.emet(Op::Saut, 0, 0, 0);
                if let Some(i) = aiguille {
                    let n = u16::try_from(defaut - i - 1).map_err(|_| "fonction trop longue")?;
                    self.h().f.ins[i] = ins(Op::Aiguille, v, 0, n);
                }
                let mut a_defaut = false;
                self.entrer(etiq, false);
                self.h().boucles.last_mut().unwrap().etiquette.get_or_insert_with(String::new);
                for (c, j) in s.cases.iter().zip(l) {
                    let la = self.ici();
                    self.viser(j.unwrap_or(defaut), la)?;
                    a_defaut |= j.is_none();
                    self.corps(&c.consequent)?;
                }
                if !a_defaut {
                    self.poser(vec![defaut])?;
                }
                let b = self.h().boucles.pop().unwrap();
                self.poser(b.sorties)?;
                self.fermer(o);
            }
            Statement::ThrowStatement(t) => {
                let r = self.expr(&t.argument)?;
                self.emet(Op::Lever, r, 0, 0);
            }
            Statement::TryStatement(t) => {
                let Some(fin) = &t.finalizer else { return self.essai(t) };
                // Exception : le bloc final, puis on relance. Autres sorties : voir `finaliser`.
                let e = self.emet(Op::Essayer, 0, 0, 0);
                let c = self.h();
                let (ctx, essais) = (c.ctx, c.essais);
                c.essais += 1;
                c.finals.push(Final { bloc: Some(fin), iter: 0, ctx, essais, jetable: None });
                if t.handler.is_some() {
                    self.essai(t)?;
                } else {
                    let o = self.declarer(t.block.scope_id.get(), &[]);
                    self.corps(&t.block.body)?;
                    self.fermer(o);
                }
                self.h().finals.pop();
                self.h().essais -= 1;
                self.emet(Op::FinEssai, 1, 0, 0);
                self.bloc_final(fin)?;
                let j = self.emet(Op::Saut, 0, 0, 0);
                self.poser(vec![e])?;
                let r = self.reg();
                self.emet(Op::Attrape, r, 0, 0);
                self.bloc_final(fin)?;
                self.emet(Op::Lever, r, 0, 0);
                self.poser(vec![j])?;
            }
            _ => return Err("instruction".into()),
        }
        Ok(())
    }
    /// `for (init; test; suite)`, sa portée déjà ouverte.
    fn boucle_for(&mut self, f: &'a ForStatement<'a>, o: bool, etiq: Option<String>) -> E {
        match &f.init {
            Some(ForStatementInit::VariableDeclaration(v)) => self.variables(v)?,
            Some(e) => {
                self.effet(e.to_expression())?;
            }
            None => {}
        }
        let sauve = self.h().libre;
        let mut fin = match &f.test {
            Some(t) => self.condition(t, false)?,
            None => vec![],
        };
        self.entrer(etiq, true);
        let debut = self.ici();
        self.instr(&f.body)?;
        let b = self.h().boucles.pop().unwrap();
        self.poser(b.reprises)?;
        if o {
            self.emet(Op::CopierCtx, 0, 0, 0);
        }
        if let Some(u) = &f.update {
            self.effet(u)?;
        }
        self.h().libre = sauve;
        // Test répété en bas : un seul saut par tour.
        match &f.test {
            Some(t) => {
                let l = self.condition(t, true)?;
                l.into_iter().try_for_each(|i| self.viser(i, debut))?;
            }
            None => {
                let j = self.emet(Op::Saut, 0, 0, 0);
                self.viser(j, debut)?;
            }
        }
        fin.extend(b.sorties);
        self.poser(fin)?;
        Ok(())
    }
    fn essai(&mut self, t: &'a TryStatement<'a>) -> E {
        let h = t.handler.as_ref().unwrap();
        let e = self.emet(Op::Essayer, 0, 0, 0);
        self.h().essais += 1;
        let o = self.declarer(t.block.scope_id.get(), &[]);
        self.corps(&t.block.body)?;
        self.fermer(o);
        self.h().essais -= 1;
        self.emet(Op::FinEssai, 1, 0, 0);
        let j = self.emet(Op::Saut, 0, 0, 0);
        self.poser(vec![e])?;
        let r = self.attrape();
        if let Some(v) = self.h().valeur {
            self.imm(Some(v), INDEF);
        }
        let o = self.declarer(h.scope_id.get(), &[]);
        if let Some(p) = &h.param {
            self.motif(&p.pattern, r)?;
        }
        let o2 = self.declarer(h.body.scope_id.get(), &[]);
        self.corps(&h.body.body)?;
        self.fermer(o2);
        self.fermer(o);
        self.poser(vec![j])
    }
    fn bloc_final(&mut self, b: &'a BlockStatement<'a>) -> E {
        // Chaque copie replace ses propres variables.
        let lieux = self.lieux.clone();
        let sauve = self.h().libre;
        let o = self.declarer(b.scope_id.get(), &[]);
        // La valeur d'un `finally` qui va à son terme est perdue.
        let valeur = self.h().valeur.take();
        self.corps(&b.body)?;
        self.h().valeur = valeur;
        self.fermer(o);
        self.h().libre = sauve;
        self.lieux = lieux;
        Ok(())
    }
    /// Avant une sortie anticipée : exécute les blocs finaux au-delà de `jusque`, du plus interne au plus externe.
    fn finaliser(&mut self, jusque: usize) -> E {
        let c = self.h();
        let (ctx, essais, finals) = (c.ctx, c.essais, c.finals.clone());
        for i in (jusque..finals.len()).rev() {
            let f = finals[i];
            let (dc, de) = (self.h().ctx - f.ctx, self.h().essais - f.essais);
            if dc > 0 {
                self.emet(Op::FermerCtx, dc, 0, 0);
            }
            if de > 0 {
                self.emet(Op::FinEssai, de, 0, 0);
            }
            let c = self.h();
            c.ctx = f.ctx;
            c.essais = f.essais;
            c.finals.truncate(i);
            match f.bloc {
                None if f.jetable.is_some() => self.liberer(f.iter, f.jetable == Some(true))?,
                Some(b) => self.bloc_final(b)?,
                None => {
                    self.emet(Op::IterFermer, f.iter, 0, 0);
                }
            }
        }
        // La suite du code, elle, reste à l'intérieur ; `sortir` complète d'après ces niveaux.
        self.restes = (self.h().ctx, self.h().essais);
        let c = self.h();
        c.ctx = ctx;
        c.essais = essais;
        c.finals = finals;
        Ok(())
    }
    fn entrer(&mut self, etiquette: Option<String>, boucle: bool) {
        let c = self.h();
        let (ctx, essais, finals) = (c.ctx, c.essais, c.finals.len());
        c.boucles.push(Boucle { etiquette, sorties: vec![], reprises: vec![], boucle, ctx, essais, finals });
    }
    fn sortir(&mut self, nom: Option<&str>, reprise: bool) -> E {
        let c = self.h();
        // `switch` porte l'étiquette vide : cible d'un `break` nu, jamais d'un `continue`.
        let i = c.boucles.iter().rposition(|b| match nom {
            Some(n) => b.etiquette.as_deref() == Some(n),
            None => b.boucle || (!reprise && b.etiquette.as_deref() == Some("")),
        });
        let i = i.ok_or("cible de saut")?;
        let (bc, be, bf) = (c.boucles[i].ctx, c.boucles[i].essais, c.boucles[i].finals);
        self.finaliser(bf)?;
        let (dc, de) = (self.restes.0 - bc, self.restes.1 - be);
        if dc > 0 {
            self.emet(Op::FermerCtx, dc, 0, 0);
        }
        if de > 0 {
            self.emet(Op::FinEssai, de, 0, 0);
        }
        let j = self.emet(Op::Saut, 0, 0, 0);
        let b = &mut self.h().boucles[i];
        if reprise { b.reprises.push(j) } else { b.sorties.push(j) }
        Ok(())
    }
    #[allow(clippy::too_many_arguments)]
    fn pour(&mut self, etiq: Option<String>, g: &'a ForStatementLeft<'a>, d: &'a Expression<'a>, corps: &'a Statement<'a>, sc: Option<ScopeId>, debut: Op, suite: Op) -> E {
        // Les noms que déclare l'en-tête sont en zone morte pendant l'expression parcourue.
        let caches: Vec<SymbolId> = sc.map_or(vec![], |sc| {
            let mut v = Usages(vec![]);
            v.visit_expression(d);
            let lus: Vec<SymbolId> = v.0.iter().filter_map(|&r| self.sc.get_reference(r).symbol_id()).collect();
            self.sc.iter_bindings_in(sc).filter(|s| lus.contains(s) && !self.lieux.contains_key(s)).collect()
        });
        let o = if caches.is_empty() {
            self.expr(d)?
        } else {
            let o = self.reg();
            caches.iter().for_each(|&s| self.tot.insert(s));
            let ouvert = self.declarer(sc, &[]);
            self.vers(d, o)?;
            self.fermer(ouvert);
            for s in sc.into_iter().flat_map(|sc| self.sc.iter_bindings_in(sc).collect::<Vec<_>>()) {
                self.lieux.remove(&s);
            }
            o
        };
        let it = self.reg();
        self.reg();
        self.reg();
        self.reg();
        self.emet(debut, it, o, 0);
        // `for…of` : une sortie anticipée ferme l'itérateur.
        let ferme = debut != Op::ClesDebut;
        let mut e = 0;
        if ferme {
            e = self.emet(Op::Essayer, 0, 0, 0);
            let c = self.h();
            let (ctx, essais) = (c.ctx, c.essais);
            c.essais += 1;
            c.finals.push(Final { bloc: None, iter: it, ctx, essais, jetable: None });
        }
        self.entrer(etiq, true);
        let la = self.ici();
        let v = self.reg();
        let j = if suite == Op::IterAsyncSuite {
            self.emet(suite, v, it, 0);
            self.attendre(v, v);
            let t = self.reg();
            self.lire_membre(t, v, &Cle::Nom("done".into()))?;
            self.lire_membre(v, v, &Cle::Nom("value".into()))?;
            let j = self.emet(Op::SautV, t, 0, 0);
            // Un itérateur ordinaire peut rendre des promesses.
            let s = self.emet(Op::SautF, it + 2, 0, 0);
            self.attendre(v, v);
            self.poser(vec![s])?;
            j
        } else {
            self.emet(suite, v, it, 0)
        };
        let ouvert = self.declarer(sc, &[]);
        match g {
            ForStatementLeft::VariableDeclaration(x) => match sorte(x) {
                None => {
                    self.motif(&x.declarations[0].id, v)?;
                    self.instr(corps)?;
                }
                Some(attend) => self.proteger(attend, |c| {
                    let etat = c.h().ressource;
                    let a = c.imm(None, if attend { VRAI } else { FAUX });
                    c.noter_ressource(etat, v, a)?;
                    c.motif(&x.declarations[0].id, v)?;
                    c.instr(corps)
                })?,
            },
            g => {
                self.affecter_cible(g.to_assignment_target(), v)?;
                self.instr(corps)?;
            }
        }
        let b = self.h().boucles.pop().unwrap();
        // `continue` a déjà refermé les contextes ouverts depuis l'entrée.
        self.fermer(ouvert);
        self.poser(b.reprises)?;
        let s = self.emet(Op::Saut, 0, 0, 0);
        self.viser(s, la)?;
        if !ferme {
            self.poser(vec![j])?;
            return self.poser(b.sorties);
        }
        self.h().finals.pop();
        self.h().essais -= 1;
        let mut fin = vec![];
        if !b.sorties.is_empty() {
            self.poser(b.sorties)?;
            self.emet(Op::FinEssai, 1, 0, 0);
            self.emet(Op::IterFermer, it, 0, 0);
            fin.push(self.emet(Op::Saut, 0, 0, 0));
        }
        self.poser(vec![j])?;
        self.emet(Op::FinEssai, 1, 0, 0);
        fin.push(self.emet(Op::Saut, 0, 0, 0));
        self.poser(vec![e])?;
        let r = self.reg();
        self.emet(Op::Attrape, r, 0, 0);
        self.emet(Op::IterFermer, it, r, 1);
        self.emet(Op::Lever, r, 0, 0);
        self.poser(fin)
    }
    fn variables(&mut self, v: &'a VariableDeclaration<'a>) -> E {
        if let Some(attend) = sorte(v) {
            return self.ressources(v, attend);
        }
        for d in &v.declarations {
            let sauve = self.h().libre;
            match (&d.id, &d.init) {
                // `var` dans un `with` : le nom peut désigner une propriété de l'objet.
                (BindingPattern::BindingIdentifier(b), Some(e)) if v.kind.is_var() && !self.avec.is_empty() => {
                    let s = b.symbol_id.get().unwrap();
                    let l = self.avec_de(&b.name, Some(s), self.lieux[&s]);
                    let r = self.nommer(e, &b.name, None)?;
                    self.ecrire(l, r);
                }
                (BindingPattern::BindingIdentifier(b), Some(e)) => {
                    let l = self.lieux[&b.symbol_id.get().unwrap()];
                    self.nommer(e, &b.name, match l { Lieu::Reg(r) if !self.tot.contains(&b.symbol_id.get().unwrap()) => Some(r), _ => None }).map(|r| self.ecrire(l, r))?;
                }
                (BindingPattern::BindingIdentifier(b), None) => {
                    if !v.kind.is_var() {
                        let l = self.lieux[&b.symbol_id.get().unwrap()];
                        let r = self.imm(None, INDEF);
                        self.ecrire(l, r);
                    }
                }
                (p, Some(e)) => {
                    let r = self.expr(e)?;
                    self.motif(p, r)?;
                }
                _ => return Err("déclaration".into()),
            }
            self.h().libre = sauve;
        }
        Ok(())
    }
    /// Évalue `e` en donnant `nom` à une fonction anonyme.
    fn nommer(&mut self, e: &'a Expression<'a>, nom: &str, d: Option<Rg>) -> E<Rg> {
        match e {
            Expression::ParenthesizedExpression(p) => self.nommer(&p.expression, nom, d),
            Expression::FunctionExpression(f) if f.id.is_none() => self.fn_expr(f, nom, d),
            Expression::ArrowFunctionExpression(f) => self.fleche(f, nom, d),
            Expression::ClassExpression(c) if c.id.is_none() => self.classe(c, nom),
            // La destination peut servir dans `e` : ne l'écrire qu'à la fin.
            _ => match d {
                Some(d) => {
                    self.vers(e, d)?;
                    Ok(d)
                }
                None => self.expr(e),
            },
        }
    }
    fn motif(&mut self, p: &'a BindingPattern<'a>, r: Rg) -> E {
        match p {
            BindingPattern::BindingIdentifier(b) => {
                let l = self.lieux[&b.symbol_id.get().unwrap()];
                self.ecrire(l, r);
            }
            BindingPattern::ObjectPattern(o) => {
                if o.properties.is_empty() {
                    let v = self.texte(None, "");
                    self.emet(Op::LireEl, v, r, v);
                }
                let reste = o.rest.as_ref().map(|x| (x, self.cles_reste(r, o.properties.len())));
                for (i, q) in o.properties.iter().enumerate() {
                    let sauve = self.h().libre;
                    let v = self.reg();
                    self.lire_cle(&q.key, r, v, reste.as_ref().map(|x| x.1 + 1 + i as u16))?;
                    self.motif(&q.value, v)?;
                    self.h().libre = sauve;
                }
                if let Some((x, b)) = reste {
                    let v = self.reg();
                    self.emet(Op::ResteObj, v, b, o.properties.len() as u16);
                    self.motif(&x.argument, v)?;
                }
            }
            BindingPattern::ArrayPattern(a) => {
                // Des noms seuls ne peuvent rien lever en cours de route : pas besoin de `try`.
                let simple = a.elements.iter().all(|q| q.as_binding_pattern().is_none_or(|q| matches!(q, BindingPattern::BindingIdentifier(_)))) && a.rest.as_ref().is_none_or(|x| matches!(x.argument, BindingPattern::BindingIdentifier(_)));
                self.liste(r, !simple, a.rest.is_some(), |s, it| {
                    for q in a.elements.iter() {
                        let sauve = s.h().libre;
                        let v = s.suivant(it)?;
                        if let Some(q) = q.as_binding_pattern() {
                            s.motif(q, v)?;
                        }
                        s.h().libre = sauve;
                    }
                    if let Some(x) = &a.rest {
                        let v = s.reg();
                        s.emet(Op::IterReste, v, it, 0);
                        s.motif(&x.argument, v)?;
                    }
                    Ok(())
                })?;
            }
            BindingPattern::AssignmentPattern(a) => {
                let t = self.reg();
                self.emet(Op::Copie, t, r, 0);
                let j = self.emet(Op::SautPasIndef, t, 0, 0);
                match &a.left {
                    BindingPattern::BindingIdentifier(b) => self.nommer_vers(&a.right, &b.name, t)?,
                    _ => self.vers(&a.right, t)?,
                }
                self.poser(vec![j])?;
                self.motif(&a.left, t)?;
            }
        }
        Ok(())
    }

    /// Registres consécutifs pour `ResteObj` : l'objet, puis les clés déjà prises.
    fn cles_reste(&mut self, r: Rg, n: usize) -> Rg {
        let b = self.reg();
        self.emet(Op::Copie, b, r, 0);
        (0..n).for_each(|_| {
            self.reg();
        });
        b
    }
    /// v ← r[clé] ; `note` : registre qui retient la clé.
    fn lire_cle(&mut self, k: &'a PropertyKey<'a>, r: Rg, v: Rg, note: Option<Rg>) -> E {
        match nom_cle(k).filter(|n| !chiffre(n)) {
            Some(n) => {
                if let Some(x) = note {
                    self.texte(Some(x), &n);
                }
                self.lire_membre(v, r, &Cle::Nom(n))
            }
            None => {
                let x = match nom_cle(k) {
                    Some(n) => self.texte(None, &n),
                    None => self.expr(k.to_expression())?,
                };
                let x = if let Some(n) = note {
                    self.emet(Op::Cle, n, x, 0);
                    n
                } else {
                    x
                };
                self.emet(Op::LireEl, v, r, x);
                Ok(())
            }
        }
    }
    fn iterer(&mut self, r: Rg) -> Rg {
        let it = self.reg();
        self.reg();
        self.reg();
        self.emet(Op::IterDebut, it, r, 0);
        it
    }
    /// Valeur suivante, undefined après la fin.
    fn suivant(&mut self, it: Rg) -> E<Rg> {
        let v = self.imm(None, INDEF);
        let j = self.emet(Op::IterSuite, v, it, 0);
        self.poser(vec![j])?;
        Ok(v)
    }
    /// `[a, b.c = 1, ...d] = r`, `({a, b: c} = r)`
    fn affecter_motif(&mut self, c: &'a AssignmentTarget<'a>, r: Rg) -> E {
        match c {
            AssignmentTarget::ArrayAssignmentTarget(a) => {
                let nom = |q: &AssignmentTargetMaybeDefault| matches!(q, AssignmentTargetMaybeDefault::AssignmentTargetIdentifier(_));
                let simple = a.elements.iter().all(|q| q.as_assignment_target_maybe_default().is_none_or(nom)) && a.rest.as_ref().is_none_or(|x| matches!(x.target, AssignmentTarget::AssignmentTargetIdentifier(_)));
                self.liste(r, !simple, a.rest.is_some(), |s, it| {
                    for q in a.elements.iter() {
                        let sauve = s.h().libre;
                        match q.as_assignment_target_maybe_default() {
                            None => {
                                s.suivant(it)?;
                            }
                            Some(q) => s.affecter_apres(q, |s| s.suivant(it))?,
                        }
                        s.h().libre = sauve;
                    }
                    if let Some(x) = &a.rest {
                        // La cible s'évalue avant de vider l'itérateur.
                        let cible = match x.target.as_member_expression() {
                            Some(m) => Some(s.membre(m)?),
                            None => None,
                        };
                        let v = s.reg();
                        s.emet(Op::IterReste, v, it, 0);
                        match cible {
                            Some((o, k)) => s.ecrire_membre(o, &k, v)?,
                            None => s.affecter_cible(&x.target, v)?,
                        }
                    }
                    Ok(())
                })?;
            }
            AssignmentTarget::ObjectAssignmentTarget(o) => {
                // `{}` face à `null` ou `undefined` lève aussi.
                if o.properties.is_empty() {
                    let v = self.texte(None, "");
                    self.emet(Op::LireEl, v, r, v);
                }
                let reste = o.rest.as_ref().map(|x| (x, self.cles_reste(r, o.properties.len())));
                for (i, q) in o.properties.iter().enumerate() {
                    let sauve = self.h().libre;
                    let v = self.reg();
                    let note = reste.as_ref().map(|x| x.1 + 1 + i as u16);
                    match q {
                        AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(p) => {
                            let n = p.binding.name.to_string();
                            if let Some(x) = note {
                                self.texte(Some(x), &n);
                            }
                            self.lire_membre(v, r, &Cle::Nom(n))?;
                            if let Some(e) = &p.init {
                                let j = self.emet(Op::SautPasIndef, v, 0, 0);
                                self.nommer_vers(e, &p.binding.name, v)?;
                                self.poser(vec![j])?;
                            }
                            let l = self.lieu(&p.binding)?;
                            self.controler(&p.binding, l);
                            self.affecter_nom(&p.binding, l, v);
                        }
                        AssignmentTargetProperty::AssignmentTargetPropertyProperty(p) => {
                            if nom_cle(&p.name).is_some() {
                                self.affecter_apres(&p.binding, |s| {
                                    s.lire_cle(&p.name, r, v, note)?;
                                    Ok(v)
                                })?;
                            } else {
                                self.lire_cle(&p.name, r, v, note)?;
                                self.affecter_defaut(&p.binding, v)?;
                            }
                        }
                    }
                    self.h().libre = sauve;
                }
                if let Some((x, b)) = reste {
                    let v = self.reg();
                    self.emet(Op::ResteObj, v, b, o.properties.len() as u16);
                    self.affecter_cible(&x.target, v)?;
                }
            }
            _ => return Err("cible d'affectation".into()),
        }
        Ok(())
    }
    /// Une cible qui est une propriété s'évalue avant la lecture de la valeur qu'elle recevra.
    fn affecter_apres(&mut self, c: &'a AssignmentTargetMaybeDefault<'a>, lire: impl FnOnce(&mut Self) -> E<Rg>) -> E {
        let (cible, defaut) = match c {
            AssignmentTargetMaybeDefault::AssignmentTargetWithDefault(d) => (d.binding.as_member_expression(), Some(&d.init)),
            c => (c.to_assignment_target().as_member_expression(), None),
        };
        let Some(m) = cible else {
            let v = lire(self)?;
            return self.affecter_defaut(c, v);
        };
        let (o, k) = self.membre(m)?;
        let v = lire(self)?;
        if let Some(e) = defaut {
            let j = self.emet(Op::SautPasIndef, v, 0, 0);
            self.vers(e, v)?;
            self.poser(vec![j])?;
        }
        self.ecrire_membre(o, &k, v)
    }
    /// Parcourt `r` pour un motif de liste, puis ferme l'itérateur, sauf s'il a été vidé par `...`.
    /// `garde` : le ferme aussi quand le motif est interrompu (exception, `return` d'un générateur).
    fn liste(&mut self, r: Rg, garde: bool, vide: bool, f: impl FnOnce(&mut Self, Rg) -> E) -> E {
        let it = self.iterer(r);
        if !garde {
            f(self, it)?;
            if !vide {
                self.emet(Op::IterFermer, it, 0, 0);
            }
            return Ok(());
        }
        let e = self.emet(Op::Essayer, 0, 0, 0);
        let c = self.h();
        let (ctx, essais) = (c.ctx, c.essais);
        c.essais += 1;
        c.finals.push(Final { bloc: None, iter: it, ctx, essais, jetable: None });
        f(self, it)?;
        self.h().finals.pop();
        self.h().essais -= 1;
        self.emet(Op::FinEssai, 1, 0, 0);
        if !vide {
            self.emet(Op::IterFermer, it, 0, 0);
        }
        let fin = self.emet(Op::Saut, 0, 0, 0);
        self.poser(vec![e])?;
        let x = self.reg();
        self.emet(Op::Attrape, x, 0, 0);
        self.emet(Op::IterFermer, it, x, 1);
        self.emet(Op::Lever, x, 0, 0);
        self.poser(vec![fin])
    }
    fn affecter_defaut(&mut self, c: &'a AssignmentTargetMaybeDefault<'a>, v: Rg) -> E {
        if let AssignmentTargetMaybeDefault::AssignmentTargetWithDefault(d) = c {
            let j = self.emet(Op::SautPasIndef, v, 0, 0);
            match &d.binding {
                AssignmentTarget::AssignmentTargetIdentifier(i) => self.nommer_vers(&d.init, &i.name, v)?,
                _ => self.vers(&d.init, v)?,
            }
            self.poser(vec![j])?;
            return self.affecter_cible(&d.binding, v);
        }
        self.affecter_cible(c.to_assignment_target(), v)
    }
    fn nommer_vers(&mut self, e: &'a Expression<'a>, nom: &str, d: Rg) -> E {
        let sauve = self.h().libre;
        let r = self.nommer(e, nom, Some(d))?;
        self.copie(r, Some(d));
        self.h().libre = sauve;
        Ok(())
    }
    /// Affectation à une variable ; une constante lève.
    /// Le registre où calculer directement la nouvelle valeur ; aucun si l'écriture est refusée
    /// (`const`, nom d'une expression de fonction) : la liaison resterait modifiée.
    fn registre_de(&self, i: &IdentifierReference, l: Lieu) -> Option<Rg> {
        let s = i.reference_id.get().and_then(|r| self.sc.get_reference(r).symbol_id());
        match l {
            Lieu::Reg(r) if !s.is_some_and(|s| self.sc.symbol_flags(s).is_const_variable() || self.soi.contains(&s) || self.figes.contains(&s)) => Some(r),
            _ => None,
        }
    }
    fn affecter_nom(&mut self, i: &IdentifierReference, l: Lieu, r: Rg) {
        let s = i.reference_id.get().and_then(|r| self.sc.get_reference(r).symbol_id());
        if matches!(l, Lieu::Import(..)) || s.is_some_and(|s| self.sc.symbol_flags(s).is_const_variable() || self.figes.contains(&s)) {
            self.emet(Op::ConstErreur, 0, 0, 0);
        } else if s.is_some_and(|s| self.soi.contains(&s)) {
            // Le nom d'une expression de fonction ne se réaffecte pas : ignoré, ou erreur en mode strict.
            if self.c.last().is_some_and(|c| c.f.drapeaux & F_LAXE == 0) {
                self.emet(Op::ConstErreur, 0, 0, 0);
            }
        } else {
            if let Lieu::Global(n) = l {
                // Un nom que rien ne déclare, en mode strict ; un `let` peut-être encore en zone morte.
                let zone_morte = s.is_some() && self.surveillee(i);
                if zone_morte || s.is_none() && self.c.last().is_some_and(|c| c.f.drapeaux & F_LAXE == 0) {
                    self.emet32(Op::VerifGlobal, 0, n);
                }
            }
            self.ecrire(l, r);
        }
    }

    // ---- classes ----
    /// Le nom privé `#n` : écrit dans le code pour une classe évaluée une seule fois, sinon lu dans le
    /// contexte de la classe, qui en crée un neuf à chaque évaluation.
    fn prive(&mut self, n: &str) -> E<Cle> {
        let p = self.classes.iter().rev().flatten().find(|x| x.0 == n).ok_or("nom privé inconnu")?.1.clone();
        Ok(match p {
            Prive::Litteral(k) => Cle::Nom(k),
            Prive::Ctx(niveau, rang) => Cle::Reg(self.lire(Lieu::Ctx(niveau, rang), None)),
        })
    }
    /// Ce qu'il faut porter en propre pour atteindre `#n` : la marque de sa classe pour une méthode, le
    /// nom lui-même pour un membre statique. Rien pour un champ d'instance, ni depuis un `eval`.
    fn garde(&mut self, n: &str, o: Rg) -> E {
        let Some(g) = self.classes.iter().rev().flatten().find(|x| x.0 == n).and_then(|x| x.2) else { return Ok(()) };
        let k = self.prive(if g.is_empty() { n } else { g })?;
        let k = self.registre_cle(k);
        self.emet(Op::Marque, o, k, 0);
        Ok(())
    }
    /// La fonction qui donne leur sens à `super`, `new.target` et `arguments` : la plus proche non fléchée.
    fn contexte(&self) -> Contexte {
        match self.c.iter().rposition(|c| !c.fleche) {
            Some(i) if i > 0 => {
                let c = &self.c[i];
                Contexte { fonction: true, methode: c.f.drapeaux & (F_METHODE | F_CLASSE) != 0, champ: c.champ, derive: c.derive, locale: true }
            }
            _ => Contexte { locale: self.c.len() > 1 || self.eval.locale, ..self.eval.clone() },
        }
    }
    /// Clé d'un membre de classe ou d'objet, dans un registre.
    fn cle_membre(&mut self, k: &'a PropertyKey<'a>) -> E<Rg> {
        if let PropertyKey::PrivateIdentifier(p) = k {
            let k = self.prive(&p.name)?;
            return Ok(self.registre_cle(k));
        }
        match nom_cle(k) {
            Some(n) => Ok(self.texte(None, &n)),
            None => {
                let r = self.reg();
                self.vers(k.to_expression(), r)?;
                self.emet(Op::Cle, r, r, 0);
                Ok(r)
            }
        }
    }
    /// Fonction sans texte source propre : champs de classe, constructeur implicite.
    fn interne(&mut self, nom: &str, span: oxc_span::Span, drapeaux: u32, f: impl FnOnce(&mut Self) -> E) -> E<Rg> {
        let num = self.p.fonctions.len();
        self.p.fonctions.push(vide(nom, (span.start, span.end)));
        let ctx = self.h().ctx;
        self.ouvrir(nom, 0, ctx, (span.start, span.end));
        self.h().f.drapeaux = drapeaux;
        let chaines = std::mem::take(&mut self.chaines);
        let r = f(self);
        self.chaines = chaines;
        self.emet(Op::RendreIndef, 0, 0, 0);
        let c = self.c.pop().unwrap();
        r?;
        self.p.fonctions[num] = c.f;
        let d = self.reg();
        let k = self.constante(Constante::Fonction(num));
        self.emet32(Op::Fermeture, d, k);
        Ok(d)
    }
    fn classe(&mut self, c: &'a Class<'a>, nom: &str) -> E<Rg> {
        let mut prives = vec![];
        for m in &c.body.body {
            if let Some(PropertyKey::PrivateIdentifier(p)) = m.property_key() {
                // Un `get` et un `set` de même nom n'en font qu'un.
                if !prives.iter().any(|x| x == p.name.as_str()) {
                    prives.push(p.name.to_string());
                }
            }
        }
        // Les méthodes d'instance partagent une marque de classe, posée sur chaque objet construit ; un
        // membre statique se vérifie par son nom même.
        let membre = |n: &str| {
            let mut methode = false;
            for m in &c.body.body {
                if let Some(PropertyKey::PrivateIdentifier(p)) = m.property_key() {
                    if p.name.as_str() == n {
                        if m.r#static() {
                            return Some("");
                        }
                        methode |= matches!(m, ClassElement::MethodDefinition(_));
                    }
                }
            }
            methode.then_some("@i")
        };
        let mut gardes: Vec<Option<&'static str>> = prives.iter().map(|n| membre(n)).collect();
        let marque = gardes.contains(&Some("@i"));
        if marque {
            prives.push("@i".into());
            gardes.push(None);
        }
        // Le résultat reste après la fermeture du contexte de la classe.
        let res = self.reg();
        let parent = self.reg();
        let ouvert = self.declarer(c.scope_id.get(), &[]);
        // Le nom est constant dans la classe ; si quelque chose le réaffecte ailleurs, la classe en
        // garde sa propre liaison.
        let soi = c.id.as_ref().and_then(|i| i.symbol_id.get().map(|s| (s, i.name.as_str())));
        let mut dehors = None;
        if let Some((s, _)) = soi {
            self.figes.push(s);
            if c.is_declaration() && self.sc.get_resolved_references(s).any(|r| r.is_write()) {
                self.emet32(Op::OuvrirCtx, 0, 1);
                self.h().ctx += 1;
                let l = Lieu::Ctx(self.h().ctx, 0);
                dehors = self.lieux.get(&s).copied();
                self.lieux.insert(s, l);
            }
        }
        if let Some(h) = c.heritage.as_ref().map(|h| &h.expression) {
            // `class C extends C` : en zone morte tant que la classe n'est pas créée.
            let lu = soi.filter(|(_, n)| self.src[h.span().start as usize..h.span().end as usize].contains(n));
            if let Some(&l) = lu.and_then(|(s, _)| self.lieux.get(&s)).filter(|l| !matches!(l, Lieu::Global(_))) {
                let r = self.imm(None, TROU);
                self.ecrire(l, r);
            }
            let ajoute = lu.filter(|(s, _)| !self.tot.contains(s)).map(|x| x.0);
            if let Some(s) = ajoute {
                self.tot.0[s.index()] = true;
            }
            self.vers(h, parent)?;
            if let Some(s) = ajoute {
                self.tot.0[s.index()] = false;
            }
        }
        // Évaluée plusieurs fois, ou contenant un `eval` qui devra les retrouver.
        let repetee = !prives.is_empty() && (self.c.len() > 1 || !self.h().boucles.is_empty() || self.src[c.span.start as usize..c.span.end as usize].contains("eval"));
        let id = c.span.start + self.decalage;
        if repetee {
            self.emet32(Op::OuvrirCtx, 0, prives.len() as u32);
            self.h().ctx += 1;
            let niveau = self.h().ctx;
            let r = self.reg();
            for (i, n) in prives.iter().enumerate() {
                let k = self.constante(Constante::Texte(format!("#{n}")));
                self.emet32(Op::NouveauPrive, r, k);
                self.ecrire(Lieu::Ctx(niveau, i as u16), r);
            }
            self.classes.push(prives.into_iter().zip(gardes).enumerate().map(|(i, (n, g))| (n, Prive::Ctx(niveau, i as u16), g)).collect());
        } else {
            self.classes.push(prives.into_iter().zip(gardes).map(|(n, g)| {
                let k = format!("\0#{n}@{id}");
                (n, Prive::Litteral(k), g)
            }).collect());
        }
        let f = self.reg();
        let proto = self.reg();
        let derive = c.heritage.is_some();
        let est_champ = |m: &&'a ClassElement<'a>, st: bool| match m {
            ClassElement::PropertyDefinition(p) => p.r#static == st,
            ClassElement::StaticBlock(_) => st,
            _ => false,
        };
        let champs = marque || c.body.body.iter().any(|m| est_champ(&m, false));
        let dr = F_CLASSE | if derive { F_DERIVE } else { 0 };
        let ctor = c.body.body.iter().find_map(|m| match m {
            ClassElement::MethodDefinition(m) if m.kind == MethodDefinitionKind::Constructor && m.value.body.is_some() => Some(m),
            _ => None,
        });
        let r = match ctor {
            Some(m) => {
                self.extra = dr;
                self.champs = champs && !derive;
                let num = self.p.fonctions.len();
                let r = self.fn_expr(&m.value, nom, Some(f))?;
                // Le texte du constructeur est celui de la classe entière.
                self.p.fonctions[num].source = (c.span.start + self.decalage, c.span.end + self.decalage);
                r
            }
            None => self.interne(nom, c.span, dr | if derive { F_RESTE } else { 0 }, |s| {
                if derive {
                    s.h().f.params = 1;
                    s.h().f.registres = 2;
                    s.h().libre = 2;
                    s.emet(Op::Reste, 1, 0, 0);
                    let b = s.reg();
                    s.reg();
                    let l = s.reg();
                    s.emet(Op::Copie, l, 1, 0);
                    s.emet(Op::SuperAppel, 0, b, 0);
                }
                if champs {
                    s.emet(Op::Champs, 0, 0, 0);
                }
                Ok(())
            })?,
        };
        self.copie(r, Some(f));
        self.emet(Op::Classe, f, parent, derive as u16);
        if let Some(s) = c.id.as_ref().and_then(|i| i.symbol_id.get()) {
            // Le nom de la classe est lisible par ses méthodes.
            if let (Some(&l), true) = (self.lieux.get(&s), self.sc.symbol_scope_id(s) == c.scope_id.get().unwrap_or(self.sc.root_scope_id())) {
                self.ecrire(l, f);
            } else if let Some(&l) = self.lieux.get(&s).filter(|_| c.is_declaration()) {
                self.ecrire(l, f);
            }
        }
        // Clés calculées des champs : évaluées une fois, gardées dans un contexte.
        let calcules: Vec<&'a PropertyDefinition<'a>> = c.body.body.iter().filter_map(|m| match m {
            ClassElement::PropertyDefinition(p) if nom_cle(&p.key).is_none() => Some(&**p),
            _ => None,
        }).collect();
        if !calcules.is_empty() {
            self.emet32(Op::OuvrirCtx, 0, calcules.len() as u32);
            self.h().ctx += 1;
        }
        let nctx = self.h().ctx;
        let rang = |p: &PropertyDefinition<'a>| calcules.iter().position(|x| std::ptr::eq(*x, p)).map(|i| Lieu::Ctx(nctx, i as u16));
        for m in &c.body.body {
            let sauve = self.h().libre;
            match m {
                ClassElement::MethodDefinition(m) if m.kind != MethodDefinitionKind::Constructor => {
                    if m.value.body.is_none() {
                        continue;
                    }
                    let k = self.cle_membre(&m.key)?;
                    let mut n = nom_cle(&m.key).unwrap_or_default();
                    if !n.is_empty() && m.kind != MethodDefinitionKind::Method {
                        n = format!("{} {n}", if m.kind == MethodDefinitionKind::Get { "get" } else { "set" });
                    }
                    self.extra = F_METHODE;
                    let v = self.methode(&m.value, &n, m.span, m.r#static)?;
                    let op = match m.kind {
                        MethodDefinitionKind::Get => Op::DefGet,
                        MethodDefinitionKind::Set => Op::DefSet,
                        _ => Op::DefMethode,
                    };
                    self.emet(op, if m.r#static { f } else { proto }, k, v);
                }
                ClassElement::PropertyDefinition(p) => {
                    if let Some(l) = rang(p) {
                        let k = self.cle_membre(&p.key)?;
                        self.ecrire(l, k);
                    }
                }
                ClassElement::AccessorProperty(_) => return Err("accessor".into()),
                _ => {}
            }
            self.h().libre = sauve;
        }
        for st in [false, true] {
            if !(c.body.body.iter().any(|m| est_champ(&m, st)) || marque && !st) {
                continue;
            }
            let x = self.interne("", c.span, F_METHODE, |s| {
                s.h().champ = true;
                if marque && !st {
                    let k = s.prive("@i")?;
                    let k = s.registre_cle(k);
                    s.emet(Op::Marquer, 0, k, 0);
                }
                for m in c.body.body.iter().filter(|m| est_champ(m, st)) {
                    let sauve = s.h().libre;
                    match m {
                        ClassElement::PropertyDefinition(p) => {
                            let mut cle = None;
                            let nom = match &p.key {
                                PropertyKey::PrivateIdentifier(q) => match s.prive(&q.name)? {
                                    Cle::Nom(n) => Some(n),
                                    k => {
                                        cle = Some(s.registre_cle(k));
                                        Some(format!("#{}", q.name))
                                    }
                                },
                                k => nom_cle(k).filter(|n| !chiffre(n)),
                            };
                            let v = match &p.value {
                                Some(e) => s.nommer(e, nom.as_deref().unwrap_or("").trim_start_matches('\0').split('@').next().unwrap(), None)?,
                                None => s.imm(None, INDEF),
                            };
                            match (nom.filter(|_| cle.is_none()), rang(p)) {
                                _ if cle.is_some() => {
                                    s.emet(Op::Marquer, 0, cle.unwrap(), 1);
                                    s.emet(Op::DefinirEl, 0, cle.unwrap(), v);
                                }
                                (Some(n), _) => {
                                    if n.starts_with('\0') && !st {
                                        let k = s.texte(None, &n);
                                        s.emet(Op::Marquer, 0, k, 1);
                                    }
                                    let c = s.cache(&n, Usage::Definir)?;
                                    s.emet(Op::Definir, 0, v, c);
                                }
                                (_, Some(l)) => {
                                    let k = s.lire(l, None);
                                    s.emet(Op::DefinirEl, 0, k, v);
                                }
                                _ => {
                                    let k = s.cle_membre(&p.key)?;
                                    s.emet(Op::DefinirEl, 0, k, v);
                                }
                            }
                        }
                        ClassElement::StaticBlock(b) => {
                            let o = s.declarer(b.scope_id.get(), &[]);
                            s.corps(&b.body)?;
                            s.fermer(o);
                        }
                        _ => {}
                    }
                    s.h().libre = sauve;
                }
                Ok(())
            })?;
            if !st {
                self.emet(Op::PoserChamps, x, proto, 0);
            } else {
                // Exécutée une fois, `this` étant la classe.
                let b = self.reg();
                let t = self.reg();
                self.emet(Op::Copie, b, x, 0);
                self.emet(Op::Copie, t, f, 0);
                // `super` y désigne le parent de la classe.
                self.emet(Op::PoserChamps, b, f, 1);
                self.emet(Op::Appel, x, b, 0);
            }
        }
        if !calcules.is_empty() {
            self.emet(Op::FermerCtx, 1, 0, 0);
            self.h().ctx -= 1;
        }
        self.classes.pop();
        if repetee {
            self.emet(Op::FermerCtx, 1, 0, 0);
            self.h().ctx -= 1;
        }
        self.emet(Op::Copie, res, f, 0);
        if let Some((s, _)) = soi {
            self.figes.pop();
            if let Some(l) = dehors {
                self.emet(Op::FermerCtx, 1, 0, 0);
                self.h().ctx -= 1;
                self.lieux.insert(s, l);
            }
        }
        self.fermer(ouvert);
        self.h().libre = res + 1;
        Ok(res)
    }

    // ---- conditions ----
    /// Émet le test ; rend les sauts pris quand le résultat vaut `si`. Sinon, on continue.
    fn condition(&mut self, e: &'a Expression<'a>, si: bool) -> E<Vec<usize>> {
        let sauve = self.h().libre;
        let r = self.condition_(e, si);
        self.h().libre = sauve;
        r
    }
    fn condition_(&mut self, e: &'a Expression<'a>, si: bool) -> E<Vec<usize>> {
        match e {
            Expression::ParenthesizedExpression(p) => return self.condition(&p.expression, si),
            Expression::UnaryExpression(u) if u.operator == UnaryOperator::LogicalNot => return self.condition(&u.argument, !si),
            Expression::LogicalExpression(l) if l.operator != LogicalOperator::Coalesce => {
                // `a && b` faux dès que a est faux ; `a || b` vrai dès que a est vrai.
                let court = l.operator == LogicalOperator::Or;
                if court == si {
                    let mut a = self.condition(&l.left, si)?;
                    a.extend(self.condition(&l.right, si)?);
                    return Ok(a);
                }
                let a = self.condition(&l.left, court)?;
                let b = self.condition(&l.right, si)?;
                self.poser(a)?;
                return Ok(b);
            }
            Expression::SequenceExpression(s) => {
                let (d, l) = s.expressions.split_last().unwrap();
                for x in l {
                    self.effet(x)?;
                }
                return self.condition(d, si);
            }
            Expression::BinaryExpression(b) => {
                use BinaryOperator::*;
                let (eg, strict) = match b.operator {
                    StrictEquality => (true, true),
                    StrictInequality => (false, true),
                    Equality => (true, false),
                    Inequality => (false, false),
                    LessThan | LessEqualThan | GreaterThan | GreaterEqualThan => {
                        let (x, y) = self.paire(&b.left, &b.right)?;
                        let op = match (b.operator, si) {
                            (LessThan, true) => Op::SautLt,
                            (LessThan, _) => Op::SautPasLt,
                            (LessEqualThan, true) => Op::SautLe,
                            (LessEqualThan, _) => Op::SautPasLe,
                            (GreaterThan, true) => Op::SautGt,
                            (GreaterThan, _) => Op::SautPasGt,
                            (_, true) => Op::SautGe,
                            _ => Op::SautPasGe,
                        };
                        return Ok(vec![self.emet(op, x, y, 0)]);
                    }
                    _ => return self.par_valeur(e, si),
                };
                let pris = eg == si;
                for (x, y) in [(&b.left, &b.right), (&b.right, &b.left)] {
                    if matches!(x, Expression::NullLiteral(_)) {
                        let r = self.expr(y)?;
                        let op = match (strict, pris) {
                            (true, true) => Op::SautNul,
                            (true, _) => Op::SautPasNul,
                            (_, true) => Op::SautRien,
                            _ => Op::SautPasRien,
                        };
                        // `== null` : `document.all` y passe aussi, pas dans `??` ni `?.`.
                        return Ok(vec![self.emet(op, r, !strict as u16, 0)]);
                    }
                    if strict && est_indef(x) {
                        let r = self.expr(y)?;
                        return Ok(vec![self.emet(if pris { Op::SautIndef } else { Op::SautPasIndef }, r, 0, 0)]);
                    }
                    if let (Expression::StringLiteral(s), Expression::UnaryExpression(u)) = (x, y) {
                        if let (UnaryOperator::Typeof, Some(t)) = (u.operator, TYPES.iter().position(|t| s.value == *t)) {
                            if self.avec.is_empty() && !self.libre_globale(&u.argument) {
                                let r = self.expr(&u.argument)?;
                                return Ok(vec![self.emet(if pris { Op::SautType } else { Op::SautPasType }, r, t as u16, 0)]);
                            }
                        }
                    }
                }
                if strict {
                    for (x, y) in [(&b.left, &b.right), (&b.right, &b.left)] {
                        if let Some(v) = immediat(x) {
                            let r = self.expr(y)?;
                            return Ok(vec![self.emet(if pris { Op::SautSegI } else { Op::SautSneI }, r, v, 0)]);
                        }
                    }
                }
                let (x, y) = self.paire(&b.left, &b.right)?;
                let op = match (strict, pris) {
                    (true, true) => Op::SautSeg,
                    (true, _) => Op::SautSne,
                    (_, true) => Op::SautEg,
                    _ => Op::SautNe,
                };
                return Ok(vec![self.emet(op, x, y, 0)]);
            }
            _ => {}
        }
        self.par_valeur(e, si)
    }
    fn par_valeur(&mut self, e: &'a Expression<'a>, si: bool) -> E<Vec<usize>> {
        let r = self.expr(e)?;
        Ok(vec![self.emet(if si { Op::SautV } else { Op::SautF }, r, 0, 0)])
    }
    fn libre_globale(&self, e: &Expression) -> bool {
        self.avec.is_empty() && matches!(e, Expression::Identifier(i) if !self.externes.contains_key(i.name.as_str()) && i.reference_id.get().is_none_or(|r| self.sc.get_reference(r).symbol_id().is_none()))
    }

    // ---- expressions ----
    fn paire(&mut self, a: &'a Expression<'a>, b: &'a Expression<'a>) -> E<(Rg, Rg)> {
        let mut x = self.expr(a)?;
        if self.est_local(x) && affecte(b) {
            let t = self.reg();
            self.emet(Op::Copie, t, x, 0);
            x = t;
        }
        Ok((x, self.expr(b)?))
    }
    fn local(&mut self, s: SymbolId, r: Rg) {
        self.lieux.insert(s, Lieu::Reg(r));
        let l = &mut self.h().locaux;
        if l.len() <= r as usize {
            l.resize(r as usize + 1, false)
        }
        l[r as usize] = true;
    }
    fn est_local(&self, r: Rg) -> bool {
        let c = self.c.last().unwrap();
        r <= c.f.params || c.locaux.get(r as usize).copied().unwrap_or(false)
    }
    /// Résultat dans un registre au choix (celui de la variable si c'en est une).
    fn expr(&mut self, e: &'a Expression<'a>) -> E<Rg> {
        self.val(e, None)
    }
    /// Résultat dans `d`, écrit en dernier.
    fn vers(&mut self, e: &'a Expression<'a>, d: Rg) -> E {
        let sauve = self.h().libre;
        let r = self.val(e, Some(d))?;
        if r != d {
            self.emet(Op::Copie, d, r, 0);
        }
        self.h().libre = sauve;
        Ok(())
    }
    /// Pour ses effets seulement.
    fn effet(&mut self, e: &'a Expression<'a>) -> E {
        let sauve = self.h().libre;
        match e {
            Expression::ParenthesizedExpression(p) => self.effet(&p.expression)?,
            Expression::SequenceExpression(s) => s.expressions.iter().try_for_each(|x| self.effet(x))?,
            Expression::LogicalExpression(l) if l.operator != LogicalOperator::Coalesce => {
                let j = self.condition(&l.left, l.operator == LogicalOperator::Or)?;
                self.effet(&l.right)?;
                self.poser(j)?;
            }
            Expression::ConditionalExpression(c) => {
                let f = self.condition(&c.test, false)?;
                self.effet(&c.consequent)?;
                let j = self.emet(Op::Saut, 0, 0, 0);
                self.poser(f)?;
                self.effet(&c.alternate)?;
                self.poser(vec![j])?;
            }
            Expression::UpdateExpression(u) => {
                self.increment(u, true)?;
            }
            _ => {
                self.expr(e)?;
            }
        }
        self.h().libre = sauve;
        Ok(())
    }
    fn increment(&mut self, u: &'a UpdateExpression<'a>, prefixe: bool) -> E<Rg> {
        let n_ = if u.operator == UpdateOperator::Increment { 1i16 } else { -1 } as u16;
        let n = n_;
        match &u.argument {
            SimpleAssignmentTarget::AssignmentTargetIdentifier(i) => {
                let l = self.lieu(i)?;
                if let Some(n) = self.sous_with(l) {
                    let x = self.resoudre_avec(n);
                    let v = self.reg();
                    self.lire_resolu(v, i, &x)?;
                    let avant = self.reg();
                    self.emet(Op::Numerique, avant, v, 0);
                    let d = self.reg();
                    self.emet(Op::Inc, d, avant, n_);
                    self.ecrire_resolu(d, i, &x)?;
                    return Ok(if prefixe { d } else { avant });
                }
                self.controler(i, l);
                let r = self.lire(l, None);
                let mut avant = r;
                if !prefixe {
                    avant = self.reg();
                    self.emet(Op::Numerique, avant, r, 0);
                }
                let d = match self.registre_de(i, l) { Some(r) => r, None => self.reg() };
                self.emet(Op::Inc, d, if prefixe { r } else { avant }, n);
                self.affecter_nom(i, l, d);
                Ok(if prefixe { d } else { avant })
            }
            c => {
                let m = c.as_member_expression().ok_or("cible")?;
                let (o, k) = self.membre(m)?;
                let k = self.cle_une_fois(o, k);
                let v = self.reg();
                self.lire_membre(v, o, &k)?;
                let avant = self.reg();
                self.emet(Op::Numerique, avant, v, 0);
                let d = self.reg();
                self.emet(Op::Inc, d, avant, n);
                self.ecrire_membre(o, &k, d)?;
                Ok(if prefixe { d } else { avant })
            }
        }
    }
    fn facultatif(&mut self, oui: bool, r: Rg) -> E {
        if oui {
            let j = self.emet(Op::SautRien, r, 0, 0);
            self.chaines.last_mut().ok_or("chaîne")?.push(j);
        }
        Ok(())
    }
    fn membre(&mut self, m: &'a MemberExpression<'a>) -> E<(Rg, Cle)> {
        if matches!(m.object(), Expression::Super(_)) {
            self.ceci_lie(None);
            // Avant `super()`, `this` n'existe pas encore : refusé avant d'évaluer la clé.
            if self.h().derive && !self.h().fleche && self.h().ceci.is_none() {
                self.emet(Op::Verifier, 0, 0, 0);
            }
            let k = match m {
                MemberExpression::StaticMemberExpression(s) => self.texte(None, &s.property.name),
                MemberExpression::ComputedMemberExpression(c) => self.expr(&c.expression)?,
                _ => return Err("super.#x".into()),
            };
            return Ok((0, Cle::Super(k)));
        }
        match m {
            MemberExpression::StaticMemberExpression(s) => {
                let o = self.expr(&s.object)?;
                self.facultatif(s.optional, o)?;
                Ok((o, Cle::Nom(s.property.name.to_string())))
            }
            MemberExpression::PrivateFieldExpression(p) => {
                let o = self.expr(&p.object)?;
                self.facultatif(p.optional, o)?;
                self.garde(&p.field.name, o)?;
                let k = self.prive(&p.field.name)?;
                Ok((o, k))
            }
            MemberExpression::ComputedMemberExpression(c) if c.optional => {
                let o = self.reg();
                self.vers(&c.object, o)?;
                self.facultatif(true, o)?;
                Ok((o, Cle::Reg(self.expr(&c.expression)?)))
            }
            MemberExpression::ComputedMemberExpression(c) => {
                if let Expression::StringLiteral(s) = &c.expression {
                    if let Some(n) = s.value.as_str().filter(|n| !chiffre(n)) {
                        return Ok((self.expr(&c.object)?, Cle::Nom(n.into())));
                    }
                }
                let (o, k) = self.paire(&c.object, &c.expression)?;
                Ok((o, Cle::Reg(k)))
            }
        }
    }
    fn lire_membre(&mut self, d: Rg, o: Rg, k: &Cle) -> E {
        match k {
            Cle::Nom(n) => {
                let c = self.cache(n, Usage::Lire)?;
                self.emet(if n == "length" { Op::Longueur } else { Op::Lire }, d, o, c);
            }
            Cle::Reg(k) => {
                self.emet(Op::LireEl, d, o, *k);
            }
            Cle::Super(k) => {
                self.emet(Op::LireSuper, d, *k, 0);
            }
        }
        Ok(())
    }
    fn ecrire_membre(&mut self, o: Rg, k: &Cle, v: Rg) -> E {
        match k {
            Cle::Nom(n) => {
                let c = self.cache(n, Usage::Ecrire)?;
                self.emet(Op::Ecrire, o, v, c);
            }
            Cle::Super(k) => {
                self.emet(Op::EcrireSuper, *k, v, 0);
            }
            Cle::Reg(k) => {
                self.emet(Op::EcrireEl, o, *k, v);
            }
        }
        Ok(())
    }
    fn affecter_cible(&mut self, c: &'a AssignmentTarget<'a>, r: Rg) -> E {
        match c {
            AssignmentTarget::AssignmentTargetIdentifier(i) => {
                let l = self.lieu(i)?;
                self.controler(i, l);
                self.affecter_nom(i, l, r);
                Ok(())
            }
            c => match c.as_member_expression() {
                Some(m) => {
                    let (o, k) = self.membre(m)?;
                    self.ecrire_membre(o, &k, r)
                }
                None => self.affecter_motif(c, r),
            },
        }
    }
    fn fleche(&mut self, f: &'a ArrowFunctionExpression<'a>, nom: &str, d: Option<Rg>) -> E<Rg> {
        let avant = self.terminaux;
        let (l, e) = match &f.body {
            ArrowFunctionBody::FunctionBody(b) => {
                self.terminaux |= terminaux::demandes(&b.directives);
                (&b.statements[..], None)
            }
            b => (&[][..], b.as_expression()),
        };
        let r = self.fonction(nom, f.scope_id.get().unwrap(), &f.params, l, e, true, None, f.span, (false, f.r#async), d);
        self.terminaux = avant;
        r
    }
    fn binaire(op: BinaryOperator) -> Option<Op> {
        use BinaryOperator::*;
        Some(match op {
            Addition => Op::Add,
            Subtraction => Op::Sous,
            Multiplication => Op::Mult,
            Division => Op::Div,
            Remainder => Op::Mod,
            Exponential => Op::Puis,
            BitwiseAnd => Op::Et,
            BitwiseOR => Op::Ou,
            BitwiseXOR => Op::Oux,
            ShiftLeft => Op::Gauche,
            ShiftRight => Op::Droite,
            ShiftRightZeroFill => Op::DroiteNS,
            LessThan => Op::Lt,
            LessEqualThan => Op::Le,
            GreaterThan => Op::Gt,
            GreaterEqualThan => Op::Ge,
            Equality => Op::Eg,
            Inequality => Op::Ne,
            StrictEquality => Op::Seg,
            StrictInequality => Op::Sne,
            In => Op::Dans,
            Instanceof => Op::InstanceDe,
        })
    }
    fn calcul(&mut self, op: BinaryOperator, d: Rg, a: Rg, b: &'a Expression<'a>, rb: Option<Rg>) -> E {
        if rb.is_none() {
            if let Expression::NumericLiteral(n) = b {
                let v = n.value;
                if v.fract() == 0.0 && v.abs() < 32000.0 && (v != 0.0 || v.is_sign_positive()) {
                    if op == BinaryOperator::BitwiseAnd {
                        self.emet(Op::EtK, d, a, v as i16 as u16);
                        return Ok(());
                    }
                    if op == BinaryOperator::Subtraction && v != 0.0 {
                        // `x - n` convertit x en nombre, comme `AddI`.
                        self.emet(Op::AddI, d, a, (-v) as i16 as u16);
                        return Ok(());
                    }
                }
            }
        }
        let rb = match rb {
            Some(r) => r,
            None => self.expr(b)?,
        };
        self.emet(Self::binaire(op).unwrap(), d, a, rb);
        Ok(())
    }
    /// `this` d'une liaison partagée : lu, refusé en zone morte, et recopié dans le registre 0 pour
    /// `super.x` et les champs.
    fn ceci_lie(&mut self, d: Option<Rg>) {
        let Some((t, _)) = self.h().ceci else { return };
        self.lire(t, Some(0));
        self.emet(Op::Verifier, 0, 0, 0);
        if let Some(d) = d {
            self.emet(Op::Copie, d, 0, 0);
        }
    }
    /// Appels : r[base] = fonction, r[base+1] = this, puis arguments, dans des registres consécutifs.
    fn appel(&mut self, c: &'a CallExpression<'a>, d: Option<Rg>) -> E<Rg> {
        let d = d.unwrap_or_else(|| self.reg());
        let sauve = self.h().libre;
        let base = self.reg();
        if matches!(c.callee, Expression::Super(_)) {
            if let Some((t, f)) = self.h().ceci {
                // La fonction et `new.target` sont ceux du constructeur, lus dans son contexte.
                self.lire(f, Some(base));
                let nt = self.h().nouv_cible.ok_or("super() sans new.target")?;
                let r = self.reg();
                self.lire(nt, Some(r));
                let l = self.reg();
                self.tableau_arguments(&c.arguments, l)?;
                let v = self.reg();
                self.lire(t, Some(v));
                self.emet(Op::SuperAppel, v, base, 1);
                self.ecrire(t, v);
                self.emet(Op::Copie, 0, v, 0);
                self.emet(Op::Champs, 0, 0, 0);
                self.h().libre = sauve;
                return Ok(0);
            }
            if self.h().fleche {
                return Err("super() dans une fléchée".into());
            }
            self.reg();
            let l = self.reg();
            self.tableau_arguments(&c.arguments, l)?;
            self.emet(Op::SuperAppel, 0, base, 0);
            self.emet(Op::Champs, 0, 0, 0);
            self.h().libre = sauve;
            return Ok(0);
        }
        let ceci = self.reg();
        let mut nu = false;
        let mut cal = &c.callee;
        while let Expression::ParenthesizedExpression(p) = cal {
            cal = &p.expression;
        }
        match cal.as_member_expression() {
            Some(m) => {
                match m {
                    MemberExpression::StaticMemberExpression(s) if !matches!(s.object, Expression::Super(_)) => {
                        self.vers(&s.object, ceci)?;
                        self.facultatif(s.optional, ceci)?;
                        self.lire_membre(base, ceci, &Cle::Nom(s.property.name.to_string()))?;
                    }
                    _ => {
                        let (o, k) = self.membre(m)?;
                        self.emet(Op::Copie, ceci, o, 0);
                        self.lire_membre(base, ceci, &k)?;
                    }
                }
                self.h().libre = ceci + 1;
            }
            None => {
                // `(a?.b)()` garde `a` pour `this`.
                let m = if let Expression::ChainExpression(c) = cal { c.expression.as_member_expression() } else { None };
                if let Some(m) = m {
                    self.chaines.push(vec![]);
                    let (o, k) = self.membre(m)?;
                    self.emet(Op::Copie, ceci, o, 0);
                    self.lire_membre(base, ceci, &k)?;
                    let j = self.emet(Op::Saut, 0, 0, 0);
                    let l = self.chaines.pop().unwrap();
                    self.poser(l)?;
                    self.imm(Some(base), INDEF);
                    self.poser(vec![j])?;
                    self.h().libre = ceci + 1;
                } else {
                    // L'appel pose lui-même `this`, sauf dans un `with`.
                    nu = self.avec.is_empty() && !c.arguments.iter().any(|a| a.is_spread());
                    if !nu {
                        self.imm(Some(ceci), INDEF);
                    }
                    match cal {
                        Expression::Identifier(i) if !self.avec.is_empty() && matches!(self.lieu(i)?, Lieu::Avec(_)) => {
                            let Lieu::Avec(n) = self.lieu(i)? else { unreachable!() };
                            self.par_avec(n, |s, o, k, variables| {
                                // Une fonction déclarée par un eval ne reçoit pas cet objet.
                                if variables {
                                    s.imm(Some(ceci), INDEF);
                                } else {
                                    s.emet(Op::Copie, ceci, o, 0);
                                }
                                let _ = s.lire_membre(base, o, k);
                            }, |s, l| {
                                s.lire(l, Some(base));
                            });
                        }
                        _ => self.vers(cal, base)?,
                    }
                }
            }
        }
        self.facultatif(c.optional, base)?;
        // `eval(…)` sur le nom global : eval direct, si c'est bien l'eval d'origine à l'exécution.
        let direct = match cal {
            Expression::Identifier(i) if !c.optional && i.name == "eval" => i.reference_id.get().filter(|&r| self.sc.get_reference(r).symbol_id().is_none()),
            _ => None,
        };
        if c.arguments.iter().any(|a| a.is_spread()) {
            let l = self.reg();
            self.tableau_arguments(&c.arguments, l)?;
            if let Some(r) = direct {
                self.portee(r);
            }
            self.emet(Op::AppelEtale, base, d, if direct.is_some() { 2 } else { 0 });
        } else {
            self.arguments(&c.arguments)?;
            if let Some(r) = direct {
                self.portee(r);
            }
            let op = if direct.is_some() { Op::EvalDirect } else if nu { Op::AppelNu } else { Op::Appel };
            self.emet(op, d, base, c.arguments.len() as u16);
        }
        self.h().libre = sauve;
        Ok(d)
    }
    /// Juste avant un eval direct : les variables visibles d'ici, que l'`eval` natif relira.
    /// Nombre d'objets `with` ou de variables qui passent devant le symbole, vu d'ici.
    fn objets_devant(&mut self, s: Option<SymbolId>) -> u16 {
        let avant = self.avecs.len();
        let n = match self.avec_de("", s, Lieu::Reg(0)) {
            Lieu::Avec(n) => self.avecs[n as usize].1.len() as u16,
            _ => 0,
        };
        self.avecs.truncate(avant);
        n
    }
    fn portee(&mut self, r: ReferenceId) {
        let ctx = self.h().ctx;
        let mut l = vec![];
        let mut vus = FxHashSet::default();
        let mut s = Some(self.sc.get_reference(r).scope_id());
        let mut portee_var = s;
        while let Some(x) = portee_var.filter(|&x| !self.sc.scope_flags(x).is_function() && x != self.sc.root_scope_id()) {
            portee_var = self.sc.scope_parent_id(x);
        }
        let portee_var = portee_var.filter(|&x| x != self.sc.root_scope_id());
        // Depuis un paramètre, les `let` du corps n'existent pas encore.
        let mut dans_var = portee_var.is_some() && !self.c.last().is_some_and(|c| c.en_params);
        // Dans un paramètre par défaut, `var arguments` heurte l'objet `arguments` (ou un paramètre ainsi nommé).
        if self.c.last().is_some_and(|c| c.en_params && (!c.fleche || c.params_arguments)) {
            l.push("\u{7}arguments".to_string());
        }
        // Ni les paramètres.
        if let Some(c) = self.c.last().filter(|c| c.en_params) {
            l.extend(c.noms_params.iter().map(|n| format!("\u{7}{n}")));
        }
        while let Some(x) = s.filter(|&x| x != self.sc.root_scope_id()) {
            let mut y: Vec<SymbolId> = self.sc.iter_bindings_in(x).collect();
            y.sort();
            if dans_var {
                for &y in &y {
                    if self.sc.symbol_flags(y).is_block_scoped() && !self.sc.symbol_flags(y).is_function() {
                        l.push(format!("\u{7}{}", self.sc.symbol_name(y)));
                    }
                }
                dans_var = Some(x) != portee_var;
            }
            for y in y {
                if let Some(&Lieu::Ctx(n, i)) = self.lieux.get(&y) {
                    let nom = self.sc.symbol_name(y);
                    if n <= ctx && vus.insert(nom.to_string()) {
                        l.push(format!("{}\u{1}{i}\u{1}{nom}", ctx - n));
                        let devant = self.objets_devant(Some(y));
                        let propre = Some(x) == portee_var;
                        if devant > 0 || propre {
                            l.push(format!("\u{6}{devant}\u{1}{}\u{1}{nom}", propre as u8));
                        }
                    }
                }
            }
            s = self.sc.scope_parent_id(x);
        }
        if let Some(Lieu::Ctx(n, i)) = self.c.iter().rev().find(|c| !c.fleche).and_then(|c| c.arguments) {
            if vus.insert("arguments".into()) {
                l.push(format!("{}\u{1}{i}\u{1}arguments", ctx - n));
            }
        }
        for (nom, &(n, i)) in &self.externes {
            if !vus.contains(nom) && !nom.starts_with('#') {
                l.push(format!("{}\u{1}{i}\u{1}{nom}", ctx - n));
                // Vu d'ici : les objets ouverts depuis, plus ceux qui le précédaient déjà. La portée des
                // `var` reste la sienne tant qu'aucune fonction ne s'est ouverte.
                let (herites, propre) = self.infos.get(nom).copied().unwrap_or((0, false));
                let devant = herites + self.avec.iter().filter(|x| x.1.is_some()).count() as u16;
                let propre = propre && portee_var.is_none();
                if devant > 0 || propre {
                    l.push(format!("\u{6}{devant}\u{1}{}\u{1}{nom}", propre as u8));
                }
            }
        }
        for (nom, p, _) in self.classes.iter().rev().flatten() {
            if let Prive::Ctx(n, i) = p {
                if vus.insert(format!("#{nom}")) {
                    l.push(format!("{}\u{1}{i}\u{1}#{nom}", ctx - n));
                }
            }
        }
        for &(o, _, variables) in &self.avec {
            if let Lieu::Ctx(n, i) = o {
                l.push(format!("\u{5}{}\u{1}{i}\u{1}{}", ctx - n, variables as u8));
            }
        }
        let c = self.contexte();
        let drapeaux = c.fonction as u16 | (c.methode as u16) << 1 | (c.champ as u16) << 2 | (c.derive as u16) << 3 | (c.locale as u16) << 4;
        if drapeaux != 0 {
            l.push(format!("\u{3}{drapeaux}"));
        }
        if !l.is_empty() {
            let k = self.constante(Constante::Texte(l.join("\u{2}")));
            self.emet32(Op::PorteeEval, 0, k);
        }
    }
    fn tableau_arguments(&mut self, l: &'a [Argument<'a>], t: Rg) -> E {
        self.emet32(Op::NeufTab, t, l.len() as u32);
        for a in l {
            let sauve = self.h().libre;
            match a {
                Argument::SpreadElement(s) => {
                    let v = self.expr(&s.argument)?;
                    self.emet(Op::EtalerTab, t, v, 0);
                }
                a => {
                    let v = self.expr(a.to_expression())?;
                    self.emet(Op::Pousser, t, v, 0);
                }
            }
            self.h().libre = sauve;
        }
        Ok(())
    }
    fn arguments(&mut self, l: &'a [Argument<'a>]) -> E {
        for a in l {
            let e = a.as_expression().ok_or("argument étalé")?;
            let r = self.reg();
            self.vers(e, r)?;
        }
        Ok(())
    }
    fn val(&mut self, e: &'a Expression<'a>, d: Option<Rg>) -> E<Rg> {
        // Registre d'arrivée : jamais écrit avant la dernière lecture des opérandes.
        macro_rules! dest {
            () => {
                match d {
                    Some(d) => d,
                    None => self.reg(),
                }
            };
        }
        Ok(match e {
            Expression::ParenthesizedExpression(p) => return self.val(&p.expression, d),
            Expression::NumericLiteral(n) => {
                let v = n.value;
                if v.fract() == 0.0 && v.abs() < 2e9 && tient(v as i64) && (v != 0.0 || v.is_sign_positive()) {
                    self.imm(d, ent(v as i32))
                } else {
                    let k = self.constante(Constante::Reel(v.to_bits()));
                    let r = dest!();
                    self.emet32(Op::Const, r, k);
                    r
                }
            }
            Expression::StringLiteral(s) => self.texte_js(d, &s.value),
            Expression::BigIntLiteral(n) => {
                let k = self.constante(Constante::Grand(n.value.to_string()));
                let r = dest!();
                self.emet32(Op::Const, r, k);
                r
            }
            Expression::BooleanLiteral(b) => self.imm(d, if b.value { VRAI } else { FAUX }),
            Expression::NullLiteral(_) => self.imm(d, NUL),
            Expression::Identifier(i) => {
                if i.name == "undefined" {
                    return Ok(self.imm(d, INDEF));
                }
                // `NaN` et `Infinity` ne se réécrivent pas : sans déclaration ni `with`, ce sont des constantes.
                if (i.name == "NaN" || i.name == "Infinity") && self.avec.is_empty() && !self.externes.contains_key(i.name.as_str()) && i.reference_id.get().is_some_and(|r| self.sc.get_reference(r).symbol_id().is_none()) {
                    let k = self.constante(Constante::Reel(if i.name == "NaN" { f64::NAN } else { f64::INFINITY }.to_bits()));
                    let r = dest!();
                    self.emet32(Op::Const, r, k);
                    return Ok(r);
                }
                if i.name == "arguments" {
                    if i.reference_id.get().is_none_or(|r| self.sc.get_reference(r).symbol_id().is_none()) {
                        // Une fléchée lit ceux de la fonction qui l'entoure.
                        let c = self.c.iter().rev().find(|c| !c.fleche).and_then(|c| c.arguments);
                        if let Some(l) = c {
                            return Ok(self.lire(l, d));
                        }
                    }
                }
                let l = self.lieu(i)?;
                if matches!(l, Lieu::Ctx(..)) && self.surveillee(i) {
                    // Contrôlée par la lecture elle-même.
                    let r = self.lire(l, d);
                    let x = self.h().f.ins.last_mut().unwrap();
                    *x = *x & !0xffff | Op::LireCtxV as u64;
                    return Ok(r);
                }
                self.controler(i, l);
                self.lire(l, d)
            }
            Expression::ThisExpression(_) if self.h().ceci.is_some() => {
                let r = dest!();
                self.ceci_lie(Some(r));
                r
            }
            Expression::ThisExpression(_) => match d {
                Some(d) => {
                    self.emet(Op::Copie, d, 0, 0);
                    d
                }
                None => 0,
            },
            Expression::TemplateLiteral(t) => {
                let r = dest!();
                let sauve = self.h().libre;
                let base = self.h().libre;
                let mut n = 0;
                for (i, q) in t.quasis.iter().enumerate() {
                    let s = q.value.cooked.as_ref().and_then(|s| s.as_str()).map(vrai).ok_or("gabarit")?;
                    if !s.is_empty() || t.expressions.is_empty() {
                        let x = self.reg();
                        self.texte(Some(x), &s);
                        n += 1;
                    }
                    if let Some(e) = t.expressions.get(i) {
                        let x = self.reg();
                        self.vers(e, x)?;
                        self.emet(Op::Texte, x, x, 0);
                        n += 1;
                    }
                }
                self.emet(Op::Coller, r, base, n);
                self.h().libre = sauve;
                r
            }
            Expression::ObjectExpression(o) => {
                let sauve = self.h().libre;
                if let Some(noms) = noms_simples(o).filter(|n| (1..=PLAGE_MAX).contains(&n.len()) && sauve < 900 && self.h().f.caches.len() < PARTAGE) {
                    for (p, n) in o.properties.iter().zip(&noms) {
                        let ObjectPropertyKind::ObjectProperty(p) = p else { unreachable!() };
                        let x = self.reg();
                        self.nommer_vers(&p.value, n, x)?;
                    }
                    let mut c = 0;
                    for (i, n) in noms.iter().enumerate() {
                        let x = self.cache(n, Usage::Litteral)?;
                        if i == 0 { c = x }
                    }
                    self.h().libre = sauve;
                    let d = d.unwrap_or_else(|| self.reg());
                    self.emet(Op::LitObj, d, sauve | (noms.len() as u16) << 10, c);
                    return Ok(d);
                }
                // Construit à part : `d` peut être lu par les valeurs.
                let r = self.reg();
                let n = o.properties.iter().map(|p| if matches!(p, ObjectPropertyKind::SpreadProperty(_)) { 4 } else { 1 }).sum::<usize>().min(32);
                self.emet(Op::NeufObj, r, n as u16, 0);
                for p in &o.properties {
                    let s2 = self.h().libre;
                    match p {
                        ObjectPropertyKind::SpreadProperty(s) => {
                            let v = self.expr(&s.argument)?;
                            self.emet(Op::EtalerObj, r, v, 0);
                        }
                        ObjectPropertyKind::MethodProperty(p) => {
                            let k = self.cle_membre(&p.key)?;
                            self.extra = F_METHODE;
                            let mut n = nom_cle(&p.key).unwrap_or_default();
                            if !n.is_empty() && p.kind != ObjectMethodKind::Method {
                                n = format!("{} {n}", if p.kind == ObjectMethodKind::Get { "get" } else { "set" });
                            }
                            let v = self.methode(&p.value, &n, p.span, false)?;
                            let op = match p.kind {
                                ObjectMethodKind::Get => Op::DefGet,
                                ObjectMethodKind::Set => Op::DefSet,
                                ObjectMethodKind::Method => Op::DefMethode,
                            };
                            self.emet(op, r, k, v | 0x8000);
                        }
                        ObjectPropertyKind::ObjectProperty(p) => {
                            match nom_cle(&p.key).filter(|n| !chiffre(n)) {
                                Some(n) => {
                                    if n == "__proto__" && !p.shorthand && !matches!(p.key, PropertyKey::StringLiteral(_)) {
                                        let v = self.expr(&p.value)?;
                                        self.emet(Op::Proto, r, v, 0);
                                        self.h().libre = s2;
                                        continue;
                                    }
                                    let v = self.nommer(&p.value, &n, None)?;
                                    let c = self.cache(&n, Usage::Definir)?;
                                    self.emet(Op::Definir, r, v, c);
                                }
                                None => {
                                    let k = self.reg();
                                    match nom_cle(&p.key) {
                                        Some(n) => {
                                            self.texte(Some(k), &n);
                                        }
                                        None => {
                                            self.vers(p.key.to_expression(), k)?;
                                            // La clé est convertie avant que la valeur ne soit évaluée.
                                            if !matches!(&p.value, Expression::NumericLiteral(_) | Expression::StringLiteral(_) | Expression::NullLiteral(_) | Expression::BooleanLiteral(_)) {
                                                self.emet(Op::Cle, k, k, 0);
                                            }
                                        }
                                    }
                                    let anonyme = matches!(&p.value, Expression::ArrowFunctionExpression(_)) || matches!(&p.value, Expression::FunctionExpression(f) if f.id.is_none()) || matches!(&p.value, Expression::ClassExpression(c) if c.id.is_none());
                                    let v = self.expr(&p.value)?;
                                    // Une fonction anonyme prend le nom de la clé calculée.
                                    if anonyme { self.emet(Op::DefMethode, r, k, v | 0x8000) } else { self.emet(Op::DefinirEl, r, k, v) };
                                }
                            }
                        }
                    }
                    self.h().libre = s2;
                }
                if let Some(d) = d {
                    self.emet(Op::Copie, d, r, 0);
                    self.h().libre = sauve;
                    return Ok(d);
                }
                r
            }
            Expression::ArrayExpression(a) => {
                let sauve = self.h().libre;
                if (1..=PLAGE_MAX).contains(&a.elements.len()) && sauve < 900 && !a.elements.iter().any(|x| x.is_spread()) {
                    for x in &a.elements {
                        let r = self.reg();
                        match x.as_expression() {
                            Some(e) => self.vers(e, r)?,
                            None => {
                                self.imm(Some(r), TROU);
                            }
                        }
                    }
                    self.h().libre = sauve;
                    let d = d.unwrap_or_else(|| self.reg());
                    self.emet(Op::LitTab, d, sauve | (a.elements.len() as u16) << 10, 0);
                    return Ok(d);
                }
                let r = self.reg();
                self.emet32(Op::NeufTab, r, a.elements.len() as u32);
                for x in &a.elements {
                    let s2 = self.h().libre;
                    match x {
                        ArrayExpressionElement::SpreadElement(s) => {
                            let v = self.expr(&s.argument)?;
                            self.emet(Op::EtalerTab, r, v, 0);
                        }
                        ArrayExpressionElement::Elision(_) => {
                            let v = self.imm(None, TROU);
                            self.emet(Op::Pousser, r, v, 0);
                        }
                        x => {
                            let v = self.expr(x.to_expression())?;
                            self.emet(Op::Pousser, r, v, 0);
                        }
                    }
                    self.h().libre = s2;
                }
                if let Some(d) = d {
                    self.emet(Op::Copie, d, r, 0);
                    self.h().libre = sauve;
                    return Ok(d);
                }
                r
            }
            Expression::FunctionExpression(f) => self.fn_expr(f, f.id.as_ref().map_or("", |i| i.name.as_str()), d)?,
            Expression::ArrowFunctionExpression(f) => self.fleche(f, "", d)?,
            Expression::SequenceExpression(s) => {
                let (der, l) = s.expressions.split_last().unwrap();
                l.iter().try_for_each(|x| self.effet(x))?;
                return self.val(der, d);
            }
            Expression::UnaryExpression(u) => {
                match u.operator {
                    UnaryOperator::Void => {
                        self.effet(&u.argument)?;
                        return Ok(self.imm(d, INDEF));
                    }
                    UnaryOperator::UnaryNegation => {
                        if let Expression::NumericLiteral(n) = &u.argument {
                            if n.value.fract() == 0.0 && n.value != 0.0 && n.value < 2e9 && tient(-(n.value as i64)) {
                                return Ok(self.imm(d, ent(-n.value as i32)));
                            }
                        }
                    }
                    UnaryOperator::Delete => {
                        let mut a = &u.argument;
                        while let Expression::ParenthesizedExpression(p) = a {
                            a = &p.expression;
                        }
                        if let Expression::ChainExpression(c) = a {
                            let m = c.expression.as_member_expression().ok_or("delete")?;
                            let t = self.reg();
                            self.chaines.push(vec![]);
                            let (o, k) = self.membre(m)?;
                            let k = self.registre_cle(k);
                            self.emet(Op::SupprimerEl, t, o, k);
                            let j = self.emet(Op::Saut, 0, 0, 0);
                            let l = self.chaines.pop().unwrap();
                            self.poser(l)?;
                            self.imm(Some(t), VRAI);
                            self.poser(vec![j])?;
                            return Ok(self.copie(t, d));
                        }
                        if let Some(m) = a.as_member_expression().filter(|m| matches!(m.object(), Expression::Super(_))) {
                            // La clé est évaluée, sans être convertie ; puis c'est une ReferenceError.
                            self.membre(m)?;
                            let r = self.imm(None, TROU);
                            self.emet(Op::Verifier, r, 0, 0);
                            return Ok(self.copie(r, d));
                        }
                        let Some(m) = a.as_member_expression() else {
                            if let Expression::Identifier(i) = a {
                                let l = self.lieu(i)?;
                                // Une variable déclarée ne s'efface pas.
                                let declaree = !self.en_eval && i.reference_id.get().is_some_and(|r| self.sc.get_reference(r).symbol_id().is_some());
                                if let Lieu::Avec(n) = l {
                                    let r = dest!();
                                    self.par_avec(n, |s, o, k, _| {
                                        let k = s.registre_cle(k.clone());
                                        s.emet(Op::SupprimerEl, r, o, k);
                                    }, |s, l| match l {
                                        Lieu::Global(_) if !declaree => {
                                            let n = s.g.index("globalThis");
                                            let g = s.lire(Lieu::Global(n), None);
                                            let k = s.texte(None, &i.name);
                                            s.emet(Op::SupprimerEl, r, g, k);
                                        }
                                        _ => {
                                            s.imm(Some(r), FAUX);
                                        }
                                    });
                                    return Ok(r);
                                }
                                if let (Lieu::Global(_), false) = (l, declaree) {
                                    let n = self.g.index("globalThis");
                                    let r = dest!();
                                    let g = self.lire(Lieu::Global(n), None);
                                    let k = self.texte(None, &i.name);
                                    self.emet(Op::SupprimerEl, r, g, k);
                                    return Ok(r);
                                }
                            }
                            let v = !matches!(a, Expression::Identifier(_));
                            self.effet(a)?;
                            return Ok(self.imm(d, if v { VRAI } else { FAUX }));
                        };
                        let r = dest!();
                        let (o, k) = self.membre(m)?;
                        let k = self.registre_cle(k);
                        self.emet(Op::SupprimerEl, r, o, k);
                        return Ok(r);
                    }
                    UnaryOperator::LogicalNot if matches!(&u.argument, Expression::NumericLiteral(_)) => {
                        let Expression::NumericLiteral(n) = &u.argument else { unreachable!() };
                        return Ok(self.imm(d, if n.value == 0.0 { VRAI } else { FAUX }));
                    }
                    UnaryOperator::Typeof if !self.avec.is_empty() && matches!(&u.argument, Expression::Identifier(_)) => {
                        let Expression::Identifier(i) = &u.argument else { unreachable!() };
                        let r = dest!();
                        let voulu = |s: &mut Self, l| match l {
                            Lieu::Global(n) => {
                                s.emet32(Op::TypeDeGlobal, r, n);
                            }
                            l => {
                                s.controler(i, l);
                                let t = s.lire(l, None);
                                s.emet(Op::TypeDe, r, t, 0);
                            }
                        };
                        match self.lieu(i)? {
                            Lieu::Avec(n) => self.par_avec(n, |s, o, k, _| {
                                let _ = s.lire_membre(r, o, k);
                                s.emet(Op::TypeDe, r, r, 0);
                            }, voulu),
                            l => voulu(self, l),
                        }
                        return Ok(r);
                    }
                    UnaryOperator::Typeof if self.libre_globale(&u.argument) => {
                        let Expression::Identifier(i) = &u.argument else { unreachable!() };
                        if i.name != "undefined" {
                            let n = self.g.index(&i.name);
                            let r = dest!();
                            self.emet32(Op::TypeDeGlobal, r, n);
                            return Ok(r);
                        }
                    }
                    _ => {}
                }
                let a = self.expr(&u.argument)?;
                let r = dest!();
                let op = match u.operator {
                    UnaryOperator::LogicalNot => Op::Non,
                    UnaryOperator::UnaryNegation => Op::Neg,
                    UnaryOperator::UnaryPlus => Op::Num,
                    UnaryOperator::BitwiseNot => Op::NonBits,
                    _ => Op::TypeDe,
                };
                self.emet(op, r, a, 0);
                r
            }
            Expression::UpdateExpression(u) => {
                let r = self.increment(u, u.prefix)?;
                // `y = x++` : la valeur rendue ne doit pas suivre la variable.
                if u.prefix && d.is_none() && self.est_local(r) { r } else { self.copie(r, d) }
            }
            Expression::BinaryExpression(b) => {
                let mut a = self.expr(&b.left)?;
                if self.est_local(a) && affecte(&b.right) {
                    let t = self.reg();
                    self.emet(Op::Copie, t, a, 0);
                    a = t;
                }
                let sauve = self.h().libre;
                let r = dest!();
                // Le résultat est écrit après les deux lectures : `r` peut être un opérande.
                self.calcul(b.operator, r, a, &b.right, None)?;
                self.h().libre = sauve.max(if d.is_none() { r + 1 } else { 0 });
                r
            }
            Expression::LogicalExpression(l) => {
                // Le premier opérande ne doit pas être visible dans `d` si le second le lit.
                let t = self.reg();
                self.vers(&l.left, t)?;
                let j = match l.operator {
                    LogicalOperator::And => self.emet(Op::SautF, t, 0, 0),
                    LogicalOperator::Or => self.emet(Op::SautV, t, 0, 0),
                    LogicalOperator::Coalesce => self.emet(Op::SautPasRien, t, 0, 0),
                };
                self.vers(&l.right, t)?;
                self.poser(vec![j])?;
                self.copie(t, d)
            }
            Expression::ConditionalExpression(c) => {
                let f = self.condition(&c.test, false)?;
                let t = self.reg();
                self.vers(&c.consequent, t)?;
                let j = self.emet(Op::Saut, 0, 0, 0);
                self.poser(f)?;
                self.vers(&c.alternate, t)?;
                self.poser(vec![j])?;
                self.copie(t, d)
            }
            Expression::AssignmentExpression(a) => {
                let r = self.affectation(a)?;
                self.copie(r, d)
            }
            Expression::StaticMemberExpression(_) | Expression::ComputedMemberExpression(_) => {
                let m = e.as_member_expression().unwrap();
                let r = dest!();
                self.val_membre(m, r)?;
                r
            }
            Expression::PrivateFieldExpression(_) => {
                let r = dest!();
                self.val_membre(e.as_member_expression().unwrap(), r)?;
                r
            }
            Expression::ChainExpression(c) => {
                let t = self.reg();
                self.chaines.push(vec![]);
                match c.expression.as_member_expression() {
                    Some(m) => self.val_membre(m, t)?,
                    None => {
                        let ChainElement::CallExpression(c) = &c.expression else { return Err("chaîne".into()) };
                        self.appel(c, Some(t))?;
                    }
                }
                let j = self.emet(Op::Saut, 0, 0, 0);
                let l = self.chaines.pop().unwrap();
                self.poser(l)?;
                self.imm(Some(t), INDEF);
                self.poser(vec![j])?;
                self.copie(t, d)
            }
            Expression::ClassExpression(c) => {
                let r = self.classe(c, c.id.as_ref().map_or("", |i| i.name.as_str()))?;
                self.copie(r, d)
            }
            Expression::AwaitExpression(a) => {
                let r = dest!();
                let sauve = self.h().libre;
                let v = self.expr(&a.argument)?;
                self.attendre(r, v);
                self.h().libre = sauve;
                r
            }
            Expression::YieldExpression(y) if y.delegate => {
                let t = self.reg();
                let agen = self.h().asy;
                let o = self.expr(y.argument.as_ref().unwrap())?;
                let it = self.reg();
                self.reg();
                self.reg();
                self.emet(if agen { Op::IterAsync } else { Op::IterDebut }, it, o, 0);
                let v = self.imm(None, INDEF);
                let x = self.reg();
                let la = self.ici();
                self.emet(Op::Deleguer, v, it, 0);
                let suite = self.ici();
                if agen {
                    self.attendre(v, v);
                }
                self.lire_membre(x, v, &Cle::Nom("done".into()))?;
                if agen {
                    self.lire_membre(v, v, &Cle::Nom("value".into()))?;
                }
                let fin = self.emet(Op::SautV, x, 0, 0);
                let ceder = self.ici();
                let e = self.emet(Op::Essayer, 0, 0, 0);
                self.emet(Op::Ceder, v, v, !agen as u16);
                self.emet(Op::FinEssai, 1, 0, 0);
                let s = self.emet(Op::Saut, 0, 0, 0);
                self.viser(s, la)?;
                self.poser(vec![e])?;
                // Exception ou retour demandés de l'extérieur : l'itérateur intérieur les reçoit.
                self.emet(Op::Attrape, v, 0, 0);
                let mut fins = vec![fin];
                if agen {
                    // Le résultat est attendu avant de savoir si le retour demandé a lieu.
                    let recu = self.reg();
                    self.emet(Op::Copie, recu, v, 0);
                    self.emet(Op::Deleguer, v, it, 2);
                    self.attendre(v, v);
                    self.emet(Op::VerifIterateur, v, 0, 0);
                    self.lire_membre(x, v, &Cle::Nom("done".into()))?;
                    self.lire_membre(v, v, &Cle::Nom("value".into()))?;
                    // Un itérateur ordinaire peut rendre des promesses.
                    let synchrone = self.emet(Op::SautF, it + 2, 0, 0);
                    self.attendre(v, v);
                    self.poser(vec![synchrone])?;
                    let j = self.emet(Op::SautV, x, 0, 0);
                    let s = self.emet(Op::Saut, 0, 0, 0);
                    self.viser(s, ceder)?;
                    self.poser(vec![j])?;
                    self.emet(Op::DelegueRetour, v, recu, 0);
                    fins.push(self.emet(Op::Saut, 0, 0, 0));
                } else {
                    self.emet(Op::Deleguer, v, it, 1);
                    let s = self.emet(Op::Saut, 0, 0, 0);
                    self.viser(s, suite)?;
                }
                self.poser(fins)?;
                // Sa valeur n'est lue qu'une fois fini.
                if !agen {
                    self.lire_membre(v, v, &Cle::Nom("value".into()))?;
                }
                self.emet(Op::Copie, t, v, 0);
                self.copie(t, d)
            }
            Expression::YieldExpression(y) => {
                let r = dest!();
                let sauve = self.h().libre;
                let v = match &y.argument {
                    Some(e) => self.expr(e)?,
                    None => self.imm(None, INDEF),
                };
                self.emet(Op::Ceder, r, v, 0);
                self.h().libre = sauve;
                r
            }
            Expression::RegExpLiteral(x) => {
                let (s, f) = (x.regex.pattern.text.to_string(), x.regex.flags.to_string());
                let (s, f) = (self.constante(Constante::Texte(s)), self.constante(Constante::Texte(f)));
                let r = dest!();
                self.emet(Op::Regex, r, u16::try_from(s).map_err(|_| "trop de constantes")?, u16::try_from(f).map_err(|_| "trop de constantes")?);
                r
            }
            Expression::TaggedTemplateExpression(t) => {
                let r = dest!();
                let sauve = self.h().libre;
                let (base, ceci) = (self.reg(), self.reg());
                match t.tag.as_member_expression() {
                    Some(m) => {
                        let (o, k) = self.membre(m)?;
                        self.emet(Op::Copie, ceci, o, 0);
                        self.lire_membre(base, ceci, &k)?;
                    }
                    None => {
                        self.vers(&t.tag, base)?;
                        self.imm(Some(ceci), INDEF);
                    }
                }
                self.h().libre = ceci + 1;
                let q = &t.quasi.quasis;
                let k = self.constante(Constante::Gabarit(q.iter().map(|q| q.value.cooked.as_ref().and_then(|s| s.as_str()).map(String::from)).collect(), q.iter().map(|q| q.value.raw.to_string()).collect()));
                let a = self.reg();
                self.emet32(Op::Const, a, k);
                for e in &t.quasi.expressions {
                    let a = self.reg();
                    self.vers(e, a)?;
                }
                self.emet(Op::Appel, r, base, 1 + t.quasi.expressions.len() as u16);
                self.h().libre = sauve;
                r
            }
            Expression::ImportMeta(_) => {
                let n = self.niveau_module().ok_or("SyntaxError: import.meta hors d'un module")?;
                let r = self.lire(Lieu::Ctx(n, 2), d);
                r
            }
            Expression::ImportExpression(x) => {
                let r = dest!();
                let sauve = self.h().libre;
                let base = self.reg();
                let ceci = self.reg();
                let [a, b, o, ph] = [(); 4].map(|_| self.reg());
                self.emet(Op::Importateur, base, 0, 0);
                self.imm(Some(ceci), INDEF);
                let adresse = self.adresse.clone();
                self.texte(Some(a), &adresse);
                self.vers(&x.source, b)?;
                match &x.options {
                    Some(e) => self.vers(e, o)?,
                    None => {
                        self.imm(Some(o), INDEF);
                    }
                }
                self.imm(Some(ph), crate::tas::ent(phase_de(x.phase) as i32));
                self.emet(Op::Appel, r, base, 4);
                self.h().libre = sauve;
                r
            }
            Expression::NewTarget(_) => {
                let r = dest!();
                let ici = self.c.iter().rposition(|c| !c.fleche).unwrap_or(0);
                match (self.c[ici].nouv_cible.filter(|_| ici + 1 < self.c.len()), self.cible.filter(|_| ici == 0)) {
                    (Some(l), _) => self.copie_lieu(l, r),
                    (None, Some(t)) if self.c.len() == 1 => {
                        self.emet(Op::Copie, r, t, 0);
                    }
                    _ => {
                        self.emet(Op::NouvCible, r, 0, 0);
                    }
                }
                r
            }
            Expression::PrivateInExpression(p) => {
                let r = dest!();
                let sauve = self.h().libre;
                let o = self.expr(&p.right)?;
                let g = self.classes.iter().rev().flatten().find(|x| x.0 == p.left.name.as_str()).and_then(|x| x.2);
                let k = self.prive(g.filter(|g| !g.is_empty()).unwrap_or(&p.left.name))?;
                let k = self.registre_cle(k);
                self.emet(Op::Dans, r, k, o);
                self.h().libre = sauve;
                r
            }
            Expression::CallExpression(c) => self.appel(c, d)?,
            Expression::NewExpression(n) => {
                let r = dest!();
                let sauve = self.h().libre;
                let base = self.reg();
                self.reg();
                self.vers(&n.callee, base)?;
                if n.arguments.iter().any(|a| a.is_spread()) {
                    let l = self.reg();
                    self.tableau_arguments(&n.arguments, l)?;
                    self.emet(Op::AppelEtale, base, r, 1);
                } else {
                    self.arguments(&n.arguments)?;
                    self.emet(Op::Construire, r, base, n.arguments.len() as u16);
                }
                self.h().libre = sauve;
                r
            }
            e => return Err(format!("expression {}", &self.src[e.span().start as usize..(e.span().end as usize).min(e.span().start as usize + 24)].escape_debug())),
        })
    }
    fn val_membre(&mut self, m: &'a MemberExpression<'a>, r: Rg) -> E {
        let sauve = self.h().libre;
        let (o, k) = self.membre(m)?;
        self.lire_membre(r, o, &k)?;
        self.h().libre = sauve;
        Ok(())
    }
    fn copie_lieu(&mut self, l: Lieu, r: Rg) {
        let t = self.lire(l, Some(r));
        self.copie(t, Some(r));
    }
    fn registre_cle(&mut self, k: Cle) -> Rg {
        match k {
            Cle::Nom(n) => self.texte(None, &n),
            Cle::Reg(k) | Cle::Super(k) => k,
        }
    }
    fn copie(&mut self, r: Rg, d: Option<Rg>) -> Rg {
        match d {
            Some(d) if d != r => {
                self.emet(Op::Copie, d, r, 0);
                d
            }
            _ => r,
        }
    }
    /// Sous un `with` : rang de la référence à résoudre une fois, avant le membre droit.
    fn sous_with(&self, l: Lieu) -> Option<u32> {
        match l {
            Lieu::Avec(n) if self.avecs[n as usize].1.iter().any(|x| !x.1) => Some(n),
            _ => None,
        }
    }
    /// L'objet `with` qui porte le nom, ou `undefined`.
    fn resoudre_avec(&mut self, n: u32) -> (Rg, Cle, Lieu) {
        let (nom, o, l) = self.avecs[n as usize].clone();
        let obj = self.reg();
        self.imm(Some(obj), INDEF);
        let mut fins = vec![];
        for (x, _) in o {
            let sauve = self.h().libre;
            let y = self.lire(x, None);
            let k = self.texte(None, &nom);
            self.emet(Op::DansAvec, k, k, y);
            let j = self.emet(Op::SautF, k, 0, 0);
            self.emet(Op::Copie, obj, y, 0);
            fins.push(self.emet(Op::Saut, 0, 0, 0));
            let _ = self.poser(vec![j]);
            self.h().libre = sauve;
        }
        let _ = self.poser(fins);
        (obj, Cle::Nom(nom), l)
    }
    /// L'objet porte-t-il encore le nom ? En mode strict, sa disparition lève.
    fn encore_la(&mut self, x: &(Rg, Cle, Lieu)) -> E {
        let sauve = self.h().libre;
        let Cle::Nom(nom) = &x.1 else { return Ok(()) };
        let k = self.texte(None, nom);
        self.emet(Op::Dans, k, k, x.0);
        if self.h().f.drapeaux & F_LAXE == 0 {
            let j = self.emet(Op::SautV, k, 0, 0);
            let t = self.imm(None, TROU);
            self.emet(Op::Verifier, t, 0, 0);
            self.poser(vec![j])?;
        }
        self.h().libre = sauve;
        Ok(())
    }
    fn lire_resolu(&mut self, d: Rg, i: &IdentifierReference, x: &(Rg, Cle, Lieu)) -> E {
        let j = self.emet(Op::SautIndef, x.0, 0, 0);
        self.encore_la(x)?;
        self.lire_membre(d, x.0, &x.1)?;
        let f = self.emet(Op::Saut, 0, 0, 0);
        self.poser(vec![j])?;
        self.controler(i, x.2);
        let r = self.lire(x.2, Some(d));
        self.copie(r, Some(d));
        self.poser(vec![f])
    }
    fn ecrire_resolu(&mut self, r: Rg, i: &IdentifierReference, x: &(Rg, Cle, Lieu)) -> E {
        let j = self.emet(Op::SautIndef, x.0, 0, 0);
        self.encore_la(x)?;
        self.ecrire_membre(x.0, &x.1, r)?;
        let f = self.emet(Op::Saut, 0, 0, 0);
        self.poser(vec![j])?;
        self.controler(i, x.2);
        self.affecter_nom(i, x.2, r);
        self.poser(vec![f])
    }
    fn affectation_avec(&mut self, a: &'a AssignmentExpression<'a>, i: &'a IdentifierReference<'a>, n: u32) -> E<Rg> {
        let x = self.resoudre_avec(n);
        let d = self.reg();
        if a.operator == AssignmentOperator::Assign {
            self.nommer_vers(&a.right, &i.name, d)?;
            self.ecrire_resolu(d, i, &x)?;
            return Ok(d);
        }
        self.lire_resolu(d, i, &x)?;
        if let Some(op) = a.operator.to_logical_operator() {
            let j = self.emet(match op { LogicalOperator::And => Op::SautF, LogicalOperator::Or => Op::SautV, _ => Op::SautPasRien }, d, 0, 0);
            self.nommer_vers(&a.right, &i.name, d)?;
            self.ecrire_resolu(d, i, &x)?;
            self.poser(vec![j])?;
            return Ok(d);
        }
        self.calcul(a.operator.to_binary_operator().unwrap(), d, d, &a.right, None)?;
        self.ecrire_resolu(d, i, &x)?;
        Ok(d)
    }
    /// `o[k] op= v` : la clé n'est convertie qu'une fois, et pas avant que `o` soit un objet.
    fn cle_une_fois(&mut self, o: Rg, k: Cle) -> Cle {
        match k {
            Cle::Reg(k) => {
                let t = self.reg();
                self.emet(Op::CleDe, t, k, o);
                Cle::Reg(t)
            }
            k => k,
        }
    }
    fn affectation(&mut self, a: &'a AssignmentExpression<'a>) -> E<Rg> {
        let logique = a.operator.to_logical_operator();
        if let AssignmentTarget::AssignmentTargetIdentifier(i) = &a.left {
            let l = self.lieu(i)?;
            let l0 = l;
            if let Some(n) = self.sous_with(l) {
                return self.affectation_avec(a, i, n);
            }
            if a.operator == AssignmentOperator::Assign {
                let surveillee = self.surveillee(i);
                let direct = self.registre_de(i, l).filter(|_| !surveillee);
                let r = self.nommer(&a.right, &i.name, direct)?;
                self.controler(i, l0);
                self.affecter_nom(i, l, r);
                return Ok(r);
            }
            self.controler(i, l0);
            if let Some(op) = logique {
                let t = self.reg();
                self.lire(l, Some(t));
                let j = self.emet(match op { LogicalOperator::And => Op::SautF, LogicalOperator::Or => Op::SautV, _ => Op::SautPasRien }, t, 0, 0);
                self.nommer_vers(&a.right, &i.name, t)?;
                self.affecter_nom(i, l, t);
                self.poser(vec![j])?;
                return Ok(t);
            }
            let mut x = self.lire(l, None);
            if self.est_local(x) && affecte(&a.right) {
                let t = self.reg();
                self.emet(Op::Copie, t, x, 0);
                x = t;
            }
            let d = match self.registre_de(i, l) { Some(r) => r, None => self.reg() };
            self.calcul(a.operator.to_binary_operator().unwrap(), d, x, &a.right, None)?;
            self.affecter_nom(i, l, d);
            return Ok(d);
        }
        let Some(m) = a.left.as_member_expression() else {
            // La source peut être une variable que le motif réécrit : la mettre à l'abri.
            let r = self.reg();
            self.vers(&a.right, r)?;
            self.affecter_motif(&a.left, r)?;
            return Ok(r);
        };
        let (mut o, k) = self.membre(m)?;
        if self.est_local(o) && affecte(&a.right) {
            let t = self.reg();
            self.emet(Op::Copie, t, o, 0);
            o = t;
        }
        if a.operator == AssignmentOperator::Assign {
            let r = self.expr(&a.right)?;
            self.ecrire_membre(o, &k, r)?;
            return Ok(r);
        }
        let k = self.cle_une_fois(o, k);
        let v = self.reg();
        self.lire_membre(v, o, &k)?;
        if let Some(op) = logique {
            let j = self.emet(match op { LogicalOperator::And => Op::SautF, LogicalOperator::Or => Op::SautV, _ => Op::SautPasRien }, v, 0, 0);
            self.vers(&a.right, v)?;
            self.ecrire_membre(o, &k, v)?;
            self.poser(vec![j])?;
            return Ok(v);
        }
        self.calcul(a.operator.to_binary_operator().unwrap(), v, v, &a.right, None)?;
        self.ecrire_membre(o, &k, v)?;
        Ok(v)
    }
}
#[derive(Clone)]
enum Cle {
    Nom(String),
    Reg(Rg),
    /// super[registre]
    Super(Rg),
}
/// Noms d'un objet littéral fait seulement de `nom: valeur`, tous différents.
fn noms_simples(o: &ObjectExpression) -> Option<Vec<String>> {
    let mut l: Vec<String> = Vec::with_capacity(o.properties.len());
    for p in &o.properties {
        let ObjectPropertyKind::ObjectProperty(p) = p else { return None };
        let n = nom_cle(&p.key).filter(|n| !chiffre(n) && n != "__proto__" && !l.contains(n))?;
        l.push(n);
    }
    Some(l)
}
/// Nom connu d'avance ; les autres clés s'évaluent.
fn nom_cle(k: &PropertyKey) -> Option<String> {
    match k {
        PropertyKey::StaticIdentifier(i) => Some(i.name.to_string()),
        PropertyKey::StaticStringLiteral(s) => s.value.as_str().map(|s| vrai(s).into_owned()),
        PropertyKey::StringLiteral(s) => s.value.as_str().map(|s| vrai(s).into_owned()),
        PropertyKey::StaticNumericLiteral(n) => Some(crate::vm::ecrire_nombre(n.value)),
        PropertyKey::StaticBigIntLiteral(n) => Some(n.value.to_string()),
        _ => None,
    }
}
/// Peut-être un indice : ne passe pas par les caches.
fn chiffre(n: &str) -> bool {
    n.as_bytes().first().is_some_and(u8::is_ascii_digit)
}
/// Valeur d'un littéral qui tient dans 16 bits.
fn immediat(e: &Expression) -> Option<u16> {
    match e {
        Expression::BooleanLiteral(b) => Some(crate::tas::bool_v(b.value) as u16),
        Expression::NumericLiteral(n) if n.value.fract() == 0.0 && (0.0..32000.0).contains(&n.value) => Some(ent(n.value as i32) as u16),
        _ => None,
    }
}
fn est_indef(e: &Expression) -> bool {
    match e {
        Expression::Identifier(i) => i.name == "undefined",
        Expression::UnaryExpression(u) => u.operator == UnaryOperator::Void && matches!(u.argument, Expression::NumericLiteral(_)),
        _ => false,
    }
}

/// `\0` en tête est la marque des noms privés : un vrai texte de cette forme la double (voir `Vm::installer`).
fn vrai(s: &str) -> std::borrow::Cow<'_, str> {
    if s.starts_with('\0') { format!("\0{s}").into() } else { s.into() }
}
