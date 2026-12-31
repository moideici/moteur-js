//! Interpréteur à registres. Les appels de JavaScript à JavaScript, et ceux des fonctions courantes
//! (`map`, `reduce`…) vers leur fonction de rappel, n'empilent rien côté Rust.
use crate::code::*;
use crate::compile::{self, Globales, TYPES};
use crate::grand;
use crate::vues;
use crate::{depot, objets};
use crate::natif::{self, Genre};
use crate::tas::*;
use rustc_hash::FxHashMap;

mod rapide;
pub(crate) mod royaume;
mod terminaux;

pub type Res = Result<V, ()>;

/// Racines nommées, sauvées avec le tas.
pub mod rac {
    pub const GLOB: usize = 0;
    pub const P_OBJ: usize = 1;
    pub const P_FON: usize = 2;
    pub const P_TAB: usize = 3;
    pub const P_MAP: usize = 4;
    pub const P_TXT: usize = 5;
    pub const P_NUM: usize = 6;
    pub const P_ERR: usize = 7;
    pub const P_SYM: usize = 8;
    pub const P_BOOL: usize = 9;
    pub const F_TAB: usize = 10;
    pub const F_FON: usize = 11;
    pub const F_MAP: usize = 12;
    pub const SYMS: usize = 13;
    pub const LEVE: usize = 14;
    pub const A_LENGTH: usize = 15;
    pub const A_PROTOTYPE: usize = 16;
    pub const A_CONSTRUCTOR: usize = 17;
    pub const A_NAME: usize = 18;
    pub const A_MESSAGE: usize = 19;
    pub const T_VIDE: usize = 20;
    pub const T_VRAI: usize = 28;
    pub const T_FAUX: usize = 29;
    pub const T_NUL: usize = 30;
    pub const A_TOSTRING: usize = 31;
    /// Formes de départ des littéraux, par nombre de cases en ligne.
    pub const FORMES: usize = 32;
    pub const F_SET: usize = 65;
    pub const P_SET: usize = 66;
    pub const P_DATE: usize = 67;
    pub const P_REGEX: usize = 68;
    pub const P_PROMESSE: usize = 69;
    pub const P_GEN: usize = 70;
    /// TypeError, RangeError, SyntaxError, ReferenceError, EvalError, URIError.
    pub const P_ERRS: usize = 71;
    /// Symboles privés : état interne d'un objet, champs d'une classe.
    pub const S_INTERNE: usize = 77;
    pub const S_CHAMPS: usize = 78;
    pub const S_ITER: usize = 79;
    pub const S_ASYNC: usize = 80;
    pub const S_PRIM: usize = 81;
    pub const S_TAG: usize = 82;
    pub const S_INST: usize = 83;
    pub const GLOBJ: usize = 84;
    pub const A_VALUE: usize = 85;
    pub const A_DONE: usize = 86;
    pub const A_NEXT: usize = 87;
    pub const A_RETURN: usize = 88;
    pub const A_VALUEOF: usize = 89;
    pub const F_ITERRES: usize = 90;
    pub const TACHES: usize = 91;
    pub const TACHE: usize = 92;
    /// Exception factice par laquelle `return()` traverse un générateur, et sa valeur.
    pub const SENT: usize = 93;
    pub const SENT_V: usize = 94;
    pub const A_THEN: usize = 95;
    /// Réservées au programme qui héberge le moteur.
    pub const HOTE: usize = 96;
    pub const A_STACK: usize = 104;
    pub const F_PROXY: usize = 105;
    pub const ITER_TAB: usize = 106;
    pub const A_GET: usize = 107;
    pub const A_SET: usize = 108;
    pub const REJETS: usize = 109;
    /// Méthodes de tableau en JavaScript, pour les objets qui n'en sont pas.
    pub const GENERIQUES: usize = 110;
    pub const AIDE_AGEN: usize = 111;
    pub const THEN: usize = 112;
    pub const REPRISE: usize = 113;
    pub const ITER_MAP: usize = 114;
    pub const ITER_SET: usize = 115;
    pub const F_ARGS: usize = 116;
    /// Nombre de variables globales posées par le moteur.
    pub const N_BASE: usize = 117;
    /// Autres racines libres pour le programme hôte, jusqu'à `N`.
    pub const HOTE_SUITE: usize = 118;
    /// Fonction de l'hôte pour un nom global inconnu (`<div id=x>`) : rend une valeur ou lève l'erreur.
    pub const NOMMEUR: usize = 127;
    /// Les noms que rend `typeof`.
    pub const TYPES: usize = 128;
    pub const P_BIG: usize = 136;
    /// Formes des fonctions génératrices, asynchrones, et les deux : leurs prototypes diffèrent.
    pub const F_GENFN: usize = 137;
    pub const F_ASFN: usize = 138;
    pub const F_AGFN: usize = 139;
    /// Fonction de `import()`, et objet que rend `modules.js` à sa première utilisation.
    pub const IMPORTATEUR: usize = 140;
    pub const MODULES: usize = 141;
    /// Hôte des modules donné par le programme qui héberge le moteur.
    pub const MODULES_HOTE: usize = 142;
    /// Membres d'origine de `RegExp.prototype` (voir `texte::regex_figer`).
    pub const REGEX_ORIGINE: usize = 143;
    /// Texte de la dernière recherche réussie (`RegExp.input`).
    pub const REGEX_SUJET: usize = 144;
    pub const S_UNSCOPABLES: usize = 145;
    /// `%ThrowTypeError%`, et les noms qu'il garde.
    pub const LANCEUR: usize = 146;
    pub const A_CALLER: usize = 147;
    pub const A_ARGUMENTS: usize = 148;
    /// Clé cachée de la pile d'appels d'une erreur.
    pub const S_PILE: usize = 149;
    /// Aides de `using` (voir `base.js`).
    pub const RESSOURCES: usize = 150;
    /// Fonction qui résout un `waitAsync` sur un bloc partagé.
    pub const ATTENTES: usize = 151;
    /// `Function.prototype[Symbol.hasInstance]` : `instanceof` le reconnaît sans l'appeler.
    pub const INSTANCE_ORDINAIRE: usize = 152;
    /// `%AsyncGeneratorPrototype%`
    pub const P_AGEN: usize = 153;
    /// Symboles bien connus que pose `base.js`, communs aux royaumes.
    pub const CONNUS: usize = 157;
    /// `JSON.parse` avec fonction de révision.
    pub const REVIVRE: usize = 154;
    /// `%Promise%`, et `then` pour les promesses d'une autre classe.
    pub const F_PROMESSE: usize = 155;
    pub const PUIS_ESPECE: usize = 156;
    pub const N: usize = 158;
}

/// Source d'un script, en clair ou comprimée.
struct Texte {
    clair: std::cell::OnceCell<Box<str>>,
    serre: Box<[u8]>,
}
impl Texte {
    fn lire(&self) -> &str {
        self.clair.get_or_init(|| {
            let mut s = String::new();
            let _ = std::io::Read::read_to_string(&mut flate2::read::DeflateDecoder::new(&self.serre[..]), &mut s);
            s.into()
        })
    }
    fn serrer(&mut self) {
        let Some(c) = self.clair.get().filter(|c| c.len() >= 4096) else { return };
        if self.serre.is_empty() {
            let mut z = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::fast());
            if std::io::Write::write_all(&mut z, c.as_bytes()).is_err() {
                return;
            }
            let Ok(o) = z.finish() else { return };
            self.serre = o.into_boxed_slice();
        }
        self.clair = Default::default();
    }
}

#[derive(Clone, Copy)]
pub struct Cadre {
    code: R,
    fon: R,
    ctx: V,
    pc: u32,
    pub base: u32,
    /// Plus haut mot de pile utilisé par ce cadre ou ceux d'en dessous.
    haut: u32,
    argc: u32,
    dst: u16,
    /// `new.target`, 0 pour un appel simple.
    pub nt: V,
    /// État d'un générateur ou d'une fonction asynchrone (voir `gen`).
    pub gen: R,
    genre: Genre,
}
/// Cellule d'état d'une fonction suspendue : rangs dans un VALS.
pub mod gen {
    /// 0 : au début ; 1 : suspendue ; 2 : finie ; 3 : en cours.
    pub const ETAT: usize = 2;
    pub const FON: usize = 3;
    pub const CTX: usize = 4;
    pub const PC: usize = 5;
    pub const ARGC: usize = 6;
    pub const REGS: usize = 7;
    pub const ESSAIS: usize = 8;
    /// Générateur ou promesse.
    pub const CIBLE: usize = 9;
    /// Registre qui reçoit la valeur de reprise.
    pub const RECU: usize = 10;
    pub const N: u32 = 9;
}
/// Fonctions natives fournies par le programme qui héberge le moteur (numéros à partir de `HOTES`).
pub trait Hote {
    fn appel(&self, m: &mut Vm, id: u32, b: u32, n: u32) -> Res;
}
pub const HOTES: u32 = 1 << 16;
pub enum Trouve {
    Valeur(V),
    /// Accesseur : fonction de lecture.
    Lecteur(V),
    Proxy(R),
    Absent,
}
struct Essai {
    cadre: u32,
    pc: u32,
    ctx: V,
}
pub const ERREURS: [&str; 6] = ["TypeError", "RangeError", "SyntaxError", "ReferenceError", "EvalError", "URIError"];
pub struct Vm {
    pub t: Tas,
    pile: *mut u32,
    pub cadres: Vec<Cadre>,
    essais: Vec<Essai>,
    pub rac: Vec<V>,
    /// Tables des racines des autres royaumes (voir `royaume`) ; celle du courant est vide.
    royaumes: Vec<Vec<V>>,
    pub(crate) courant: u32,
    pub(crate) multi: bool,
    pub noms: Vec<String>,
    index: FxHashMap<String, u32>,
    /// Rangs des variables globales non configurables (`var` et fonctions d'un script).
    pub globales_fixes: rustc_hash::FxHashSet<u32>,
    /// (forme, clé) → case, pour les accès sans cache propre ; vidé à chaque ramassage.
    mega: Vec<(u32, u32, u32)>,
    /// (forme, clé, mot, porteur, époque) des lectures que leur propre cache ne retient pas, et (instruction,
    /// valeur, saut) des `switch` ; vidé à chaque ramassage.
    commun: Vec<[u32; 5]>,
    /// Textes du programme déjà cherchés (adresse, longueur, texte unique) ; vidé à chaque ramassage.
    fixes: [(usize, usize, R); 16],
    /// Périme les caches qui passent par un prototype.
    epoque_proto: u32,
    pub sources: u32,
    /// Vrai : garder le texte des scripts, que `Function.prototype.toString` rend. Faux pour les
    /// bibliothèques internes, dont les fonctions s'affichent `[native code]`.
    pub garder_textes: bool,
    /// Textes gardés, avec leur position de départ (croissante).
    textes: Vec<(u32, Texte)>,
    pub non_geres: Vec<String>,
    pub debut: std::time::Instant,
    /// Appels JavaScript lancés depuis Rust en cours : le ramassage attend leur fin.
    sans_gc: u32,
    /// Première place de pile libre pour un appel lancé depuis Rust.
    bas_libre: u32,
    /// Appel demandé par une lecture ou une écriture (accesseur, piège) : fonction, this, arguments, nombre.
    pub acces: (V, V, [V; 4], u32),
    /// (prototype, cases en ligne) → forme de départ ; vidé à chaque ramassage.
    racines: FxHashMap<(V, u32), R>,
    pub regex: FxHashMap<(Vec<u16>, String), u32>,
    pub prises: Vec<Option<(usize, usize)>>,
    pub regexes: Vec<std::rc::Rc<regress::Regex>>,
    /// Dernier texte converti en 16 bits pour une expression régulière.
    pub large: (R, u32, std::rc::Rc<Vec<u16>>),
    /// Propre à ce processus : les numéros de `regexes` gardés dans le tas ne valent que pour lui.
    pub jeton: u32,
    pub alea: u64,
    /// La dernière erreur d'écriture est un refus, muet hors du mode strict.
    pub refus: bool,
    /// L'`eval` natif sur le point d'être appelé est un eval direct.
    pub(crate) eval_direct: bool,
    /// `new.target` transmis à l'eval direct qui démarre.
    pub(crate) cible_eval: V,
    pub hote: Option<std::rc::Rc<dyn Hote>>,
    /// Où reprendre après le chemin rapide : instruction et contexte.
    sortie: (*const u64, V),
    /// Nombre de cadres au lancement de la boucle en cours : en dessous, le retour va à Rust.
    fond: usize,
    /// État entre deux instructions rapides, quand elles ne s'enchaînent pas d'elles-mêmes.
    etat: (*const u64, *mut u32, u64),
    /// Tours de boucle avant de regarder l'heure.
    pub carburant: u32,
    pub echeance: Option<std::time::Instant>,
    /// Mis à vrai par un autre fil pour tout arrêter.
    pub arret: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    pub tete_taches: u32,
    /// Un script a demandé la date : son résultat ne vaut que pour maintenant.
    pub horloge: bool,
    /// Faux pour un fil qui ne doit pas s'endormir (`Atomics.wait` du fil d'une page).
    pub peut_attendre: bool,
    /// Option : appels terminaux pour tout le code strict compilé ensuite.
    pub terminaux: bool,
    /// Tampons partagés avec d'autres fils et attentes en cours (rien tant que rien n'est partagé).
    pub fils: Option<Box<crate::partage::Fils>>,
    /// Le lanceur sert les modules depuis le disque, à partir de ce fichier.
    pub disque: Option<String>,
    /// Un prototype porte un indice : les trous d'un tableau ne sont plus forcément vides, et les
    /// méthodes natives, qui les sautent, laissent la place aux génériques.
    pub indices_herites: bool,
    /// Où garder le code compilé des gros scripts.
    pub depot: Option<depot::Depot>,
    /// Instructions exécutées, par sorte (option `compter`).
    #[cfg(feature = "compter")]
    pub ops: Vec<u64>,
    #[cfg(feature = "compter")]
    pub paires: Vec<u64>,
    #[cfg(feature = "compter")]
    pub op_avant: usize,
    /// Temps passé par fonction : (cycles, instructions).
    #[cfg(feature = "compter")]
    pub temps: FxHashMap<String, (u64, u64)>,
    #[cfg(feature = "compter")]
    pub chrono: (R, String, u64, u64),
}
/// Entrées du cache commun de lecture.
const COMMUN: usize = 1024;
#[inline(always)]
fn rang_commun(f: R, cle: R) -> usize {
    ((f >> 3) ^ (cle >> 3).wrapping_mul(31)) as usize & (COMMUN - 1)
}
pub const PILE: usize = 1 << 20;

pub const CASE: u32 = 0xfffff;
/// Propriété non énumérable.
pub const CACHEE: u32 = 1 << 24;
/// La case contient une paire [lecture, écriture].
pub const ACCES: u32 = 1 << 25;
/// Non modifiable, non configurable.
pub const LECTURE: u32 = 1 << 26;
pub const FIXE: u32 = 1 << 27;
/// Forme dont une propriété au moins porte un de ces trois drapeaux.
pub const SPECIALE: u32 = 1 << 15;

impl Globales for Vm {
    fn appels_terminaux(&self) -> bool {
        self.terminaux
    }
    fn index(&mut self, nom: &str) -> u32 {
        if let Some(&i) = self.index.get(nom) {
            return i;
        }
        let i = self.noms.len() as u32;
        self.noms.push(nom.into());
        self.index.insert(nom.into(), i);
        let g = self.rac[rac::GLOB];
        let cap = self.t.l(g, 1);
        if i >= cap {
            let n = self.t.vals(cap * 2, TROU);
            for j in 0..cap as usize {
                let v = self.t.l(g, 2 + j);
                self.t.ev(n, 2 + j, v);
            }
            self.rac[rac::GLOB] = n;
        }
        for r in 0..self.royaumes.len() {
            let Some(&g) = self.royaumes[r].first() else { continue };
            let cap = self.t.l(g, 1);
            if i >= cap {
                let n = self.t.vals((i + 1).max(cap * 2), TROU);
                for j in 0..cap as usize {
                    let v = self.t.l(g, 2 + j);
                    self.t.ev(n, 2 + j, v);
                }
                self.royaumes[r][rac::GLOB] = n;
            }
        }
        i
    }
}

impl Vm {
    /// Machine vide, sans objets de base : pour recevoir une image.
    pub fn nue() -> Vm {
        // SAFETY : pages à zéro ; un mot nul est une référence nulle, ignorée du ramasse-miettes.
        let pile = unsafe { std::alloc::alloc_zeroed(std::alloc::Layout::array::<u32>(PILE + 65536).unwrap()) } as *mut u32;
        Vm { t: Tas::new(), pile, cadres: vec![], essais: vec![], rac: vec![0; rac::N], royaumes: vec![], courant: 0, multi: false, noms: vec![], index: FxHashMap::default(), globales_fixes: Default::default(), mega: vec![(0, 0, 0); 1024], commun: vec![[0; 5]; COMMUN], fixes: [(0, 0, 0); 16], epoque_proto: 1, sources: 0, garder_textes: false, textes: vec![], non_geres: vec![], debut: std::time::Instant::now(), sans_gc: 0, bas_libre: 0, acces: (0, 0, [0; 4], 0), racines: FxHashMap::default(), regex: FxHashMap::default(), regexes: vec![], prises: vec![], refus: false, eval_direct: false, cible_eval: INDEF, alea: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64 | 1), large: (0, 0, Default::default()), jeton: std::process::id() ^ std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos()) & 0x3fff_ffff, hote: None, carburant: 1 << 20, echeance: None, tete_taches: 0, horloge: false, peut_attendre: true, terminaux: false, fils: None, disque: None, indices_herites: false, depot: None, sortie: (std::ptr::null(), 0), fond: 0, etat: (std::ptr::null(), std::ptr::null_mut(), 0), #[cfg(feature = "compter")] ops: vec![0; 256], #[cfg(feature = "compter")] paires: vec![0; 65536], #[cfg(feature = "compter")] op_avant: 0, #[cfg(feature = "compter")] temps: FxHashMap::default(), #[cfg(feature = "compter")] chrono: (0, String::new(), 0, 0), arret: None }
    }
    #[cfg(feature = "compter")]
    pub fn chrono(&mut self) {
        // SAFETY : simple lecture du compteur de cycles.
        let t = unsafe { std::arch::x86_64::_rdtsc() };
        let c = self.cadres.last().map_or(0, |c| c.code);
        self.chrono.3 += 1;
        if c != self.chrono.0 {
            let n = if c == 0 { "?".into() } else { let n = self.t.l(c, 6); format!("{}@{}", self.rust(n), val_ent(self.t.l(c, 7)) as u32) };
            let (_, a, d, k) = std::mem::replace(&mut self.chrono, (c, n, 0, 0));
            let e = self.temps.entry(a).or_default();
            e.0 += t - d.min(t);
            e.1 += k;
            self.chrono.2 = unsafe { std::arch::x86_64::_rdtsc() };
        }
    }
    #[cfg(feature = "compter")]
    pub fn bilan_temps(&self) {
        let mut l: Vec<_> = self.temps.iter().filter(|x| !x.0.is_empty()).collect();
        l.sort_by_key(|x| std::cmp::Reverse(x.1 .0));
        let s: u64 = l.iter().map(|x| x.1 .0).sum();
        eprintln!("{} millions de cycles, {} ramassages dont {} complets, ancienne génération {} Ko", s / 1_000_000, self.t.mineurs, self.t.majeurs, self.t.occupe() >> 10);
        let mut o: Vec<_> = self.ops.iter().enumerate().filter(|x| *x.1 > 0).collect();
        o.sort_by_key(|x| std::cmp::Reverse(x.1));
        let n: u64 = o.iter().map(|x| x.1).sum();
        // SAFETY : seules des instructions valides ont été comptées.
        let o: Vec<String> = o.into_iter().take(40).map(|(i, k)| format!("{:?} {:.1}", unsafe { std::mem::transmute::<u16, Op>(i as u16) }, *k as f64 * 100.0 / n as f64)).collect();
        eprintln!("{n} instructions : {}", o.join(", "));
        let mut o: Vec<_> = self.paires.iter().enumerate().filter(|x| *x.1 > 0).collect();
        o.sort_by_key(|x| std::cmp::Reverse(x.1));
        let f = |i: usize| unsafe { std::mem::transmute::<u16, Op>(i as u16) };
        let o: Vec<String> = o.into_iter().take(45).map(|(i, k)| format!("{:?}>{:?} {:.1}", f(i / 256), f(i % 256), *k as f64 * 100.0 / n as f64)).collect();
        eprintln!("paires : {}", o.join(", "));
        for (n, (c, k)) in l.into_iter().take(45) {
            eprintln!("{:5.1}% {:9} {n}", *c as f64 * 100.0 / s as f64, k);
        }
    }
    pub fn new() -> Vm {
        let mut m = Vm::nue();
        m.intrinseques();
        m
    }
    /// Objets de base du royaume courant. Ce que les royaumes partagent n'est créé qu'une fois.
    fn intrinseques(&mut self) {
        let m = self;
        m.rac[rac::GLOB] = m.t.vals((m.noms.len() as u32).max(256), TROU);
        for (i, s) in [(rac::A_LENGTH, "length"), (rac::A_PROTOTYPE, "prototype"), (rac::A_CONSTRUCTOR, "constructor"), (rac::A_NAME, "name"), (rac::A_MESSAGE, "message"), (rac::T_VIDE, ""), (rac::T_VRAI, "true"), (rac::T_FAUX, "false"), (rac::T_NUL, "null"), (rac::A_TOSTRING, "toString"), (rac::A_VALUE, "value"), (rac::A_DONE, "done"), (rac::A_NEXT, "next"), (rac::A_RETURN, "return"), (rac::A_VALUEOF, "valueOf"), (rac::A_THEN, "then"), (rac::A_STACK, "stack"), (rac::A_GET, "get"), (rac::A_SET, "set"), (rac::A_CALLER, "caller"), (rac::A_ARGUMENTS, "arguments")] {
            m.rac[i] = m.nom(s);
        }
        for (i, s) in TYPES.iter().enumerate() {
            m.rac[rac::TYPES + i] = m.nom(s);
        }
        let f = m.forme_racine(NUL, 8);
        m.rac[rac::P_OBJ] = m.objet_de(f);
        let po = m.rac[rac::P_OBJ];
        // `Function.prototype` est lui-même une fonction, qui ne fait rien.
        let f = m.forme_racine(po, 0);
        let v = m.t.neuf(k::FON, 8);
        for (i, x) in [f, 0, ent(natif::numero("\0vide") as i32), 0, INDEF, 0, 0].into_iter().enumerate() {
            m.t.e(v, 1 + i, x);
        }
        m.rac[rac::P_FON] = v;
        for p in [rac::P_TAB, rac::P_MAP, rac::P_TXT, rac::P_NUM, rac::P_ERR, rac::P_SYM, rac::P_BOOL, rac::P_SET, rac::P_DATE, rac::P_REGEX, rac::P_PROMESSE, rac::P_GEN, rac::P_BIG] {
            let f = m.forme_racine(po, 8);
            m.rac[p] = m.objet_de(f);
        }
        for i in 0..=32 {
            m.rac[rac::FORMES + i] = m.forme_racine(po, i as u32);
        }
        let pe = m.rac[rac::P_ERR];
        for i in 0..6 {
            let f = m.forme_racine(pe, 4);
            m.rac[rac::P_ERRS + i] = m.objet_de(f);
        }
        for (f, p) in [(rac::F_TAB, rac::P_TAB), (rac::F_FON, rac::P_FON), (rac::F_MAP, rac::P_MAP), (rac::F_SET, rac::P_SET)] {
            m.rac[f] = m.forme_racine(m.rac[p], 0);
        }
        m.rac[rac::F_ARGS] = m.forme_racine(po, 0);
        // En attendant leurs prototypes, que pose `base.js`.
        for f in [rac::F_GENFN, rac::F_ASFN, rac::F_AGFN] {
            m.rac[f] = m.rac[rac::F_FON];
        }
        if m.rac[rac::SYMS] == 0 {
            m.rac[rac::SYMS] = m.t.vals(64, TROU);
        }
        let g = m.objet();
        let h = m.t.l(g, 0);
        m.t.e(g, 0, h | GLOBAL);
        m.rac[rac::GLOBJ] = g;
        m.rac[rac::F_PROXY] = m.forme(NUL, 0, 0, 0, 0, 0);
        let f = m.forme_racine(po, 2);
        let f = m.transition(f, m.rac[rac::A_VALUE], 0);
        m.rac[rac::F_ITERRES] = m.transition(f, m.rac[rac::A_DONE], 0);
        if m.rac[rac::TACHES] == 0 {
            m.rac[rac::TACHES] = m.tableau(0);
            m.rac[rac::REJETS] = m.tableau(0);
            m.rac[rac::SENT] = m.objet();
        }
        natif::installer(m);
    }
    /// Objet `$262`, que la suite de conformité attend de son hôte.
    pub fn global_test262(&mut self) {
        // Depuis `createRealm`, un script tourne déjà : le texte s'évalue alors sur sa pile.
        let jouer = |m: &mut Vm, s: &str| if m.cadres.is_empty() { m.executer(s).is_ok() } else { m.evaluer(s).is_ok() };
        jouer(self, "var $262 = { global: globalThis, gc() {}, evalScript: (0, eval), agent: {} };");
        // Les agents : `receiveBroadcast` reçoit un tampon vide, que le natif branche sur le bloc diffusé.
        let noms = ["agentDemarrer", "agentDiffuser", "agentRecevoir", "agentRapporter", "agentRapport", "agentDormir", "agentMaintenant", "royaume"];
        let l = self.tableau(noms.len() as u32);
        for x in noms {
            let f = self.fonction_native(natif::numero(x));
            self.pousser(l, f);
        }
        let installer = "(function (N) { const [start, broadcast, recevoir, report, getReport, sleep, monotonicNow, createRealm] = N; $262.createRealm = createRealm; const Tampon = SharedArrayBuffer;
            Object.assign($262.agent, { start, broadcast, report, getReport, sleep, monotonicNow, leaving() {},
              receiveBroadcast(f) { const sab = new Tampon(0); if (recevoir(sab)) f(sab); } });
              class AbstractModuleSource { constructor() { throw new TypeError('AbstractModuleSource cannot be constructed'); } }
              Object.defineProperty(AbstractModuleSource.prototype, Symbol.toStringTag, { configurable: true,
                get: Object.getOwnPropertyDescriptor({ get [Symbol.toStringTag]() { return undefined; } }, Symbol.toStringTag).get });
              $262.AbstractModuleSource = AbstractModuleSource; })";
        if jouer(self, "var $agents;") {
            self.global("$agents", l);
            jouer(self, &format!("{installer}($agents); delete globalThis.$agents;"));
            self.global("$agents", TROU);
        }
        let f = self.fonction_native(natif::numero("htmlDda"));
        let h = self.t.l(f, 0);
        self.t.e(f, 0, h | DDA);
        let o = self.lire_global("$262");
        let n = self.nom("IsHTMLDDA");
        self.definir(o, n, f, 0);
        let f = self.fonction_native(natif::numero("tamponDetacher"));
        let o = self.lire_global("$262");
        let n = self.nom("detachArrayBuffer");
        self.definir(o, n, f, 0);
    }
    /// Après lecture d'une image : tables Rust déduites du tas.
    pub fn rebrancher(&mut self, noms: Vec<String>) {
        self.index = noms.iter().enumerate().map(|(i, n)| (n.clone(), i as u32)).collect();
        self.noms = noms;
        self.epoque_proto += 1;
    }
    pub fn nom(&mut self, s: &str) -> R {
        let r = self.t.texte(s);
        self.t.atome(r)
    }
    pub fn global(&mut self, nom: &str, v: V) {
        let i = self.index(nom);
        self.t.ev(self.rac[rac::GLOB], 2 + i as usize, v);
    }
    pub fn lire_global(&mut self, nom: &str) -> V {
        let i = self.index(nom);
        self.t.l(self.rac[rac::GLOB], 2 + i as usize)
    }

    // ---- ramassage ----
    /// N'est appelé qu'aux points sûrs : aucune référence ne vit alors dans une variable Rust.
    #[cold]
    #[inline(never)]
    pub fn ramasser(&mut self, tout: bool) {
        if self.sans_gc > 0 {
            self.t.limite = u32::MAX;
            return;
        }
        let mut formes: Vec<(V, u32, R)> = if tout || self.t.majeur_utile() { vec![] } else { self.racines.iter().map(|(k, &f)| (k.0, k.1, f)).collect() };
        self.racines.clear();
        let Vm { t, pile, cadres, essais, rac, royaumes, .. } = self;
        let haut = cadres.last().map_or(0, |c| c.haut) as usize;
        // SAFETY : pile initialisée à zéro, `haut` en deçà de sa taille.
        let p = unsafe { std::slice::from_raw_parts_mut(*pile, haut) };
        let mut racines = |f: &mut dyn FnMut(&mut V)| {
            p.iter_mut().for_each(&mut *f);
            for c in cadres.iter_mut() {
                f(&mut c.code);
                f(&mut c.fon);
                f(&mut c.ctx);
                f(&mut c.nt);
                f(&mut c.gen);
            }
            essais.iter_mut().for_each(|e| f(&mut e.ctx));
            rac.iter_mut().for_each(&mut *f);
            royaumes.iter_mut().flatten().for_each(&mut *f);
            for x in &mut formes {
                f(&mut x.0);
                f(&mut x.2);
            }
        };
        // Mode de test : un ramassage sur sept est complet.
        let tout = tout || (t.jeune < 4096 && t.mineurs % 7 == 0);
        if tout || t.majeur_utile() { t.majeur(&mut racines) } else { t.mineur(&mut racines) }
        self.mega.iter_mut().for_each(|e| *e = (0, 0, 0));
        self.commun.fill([0; 5]);
        self.fixes.fill((0, 0, 0));
        self.racines = formes.into_iter().map(|(p, l, f)| ((p, l), f)).collect();
    }

    // ---- formes ----
    pub fn forme_racine(&mut self, proto: V, lignes: u32) -> R {
        if let Some(&f) = self.racines.get(&(proto, lignes)) {
            return f;
        }
        let f = self.forme_racine_(proto, lignes);
        self.racines.insert((proto, lignes), f);
        f
    }
    fn forme_racine_(&mut self, proto: V, lignes: u32) -> R {
        if est_ref(proto) {
            let h = self.t.l(proto, 0);
            self.t.e(proto, 0, h | PROTO);
        }
        self.forme(proto, 0, 0, 0, 0, lignes)
    }
    fn forme(&mut self, proto: V, parent: R, cle: R, case: u32, nombre: u32, lignes: u32) -> R {
        let r = self.t.neuf(k::FORME, 10);
        for (i, v) in [proto, parent, cle, ent(case as i32), ent(nombre as i32), ent(lignes as i32), 0, 0, 0].into_iter().enumerate() {
            self.t.e(r, i + 1, v);
        }
        r
    }
    #[inline(always)]
    pub fn nombre(&self, f: R) -> u32 {
        val_ent(self.t.l(f, 5)) as u32
    }
    #[inline(always)]
    pub fn lignes(&self, f: R) -> u32 {
        val_ent(self.t.l(f, 6)) as u32
    }
    #[inline(always)]
    fn hache(&self, cle: R) -> usize {
        self.t.l(cle, if self.t.sorte(cle) == k::SYM { 1 } else { 2 }) as usize
    }
    /// Case (et drapeaux) de `cle` dans une forme.
    pub fn chercher(&mut self, f: R, cle: R) -> Option<u32> {
        let n = self.nombre(f);
        if n == 0 {
            return None;
        }
        let mut t = self.t.l(f, 8);
        if t == 0 {
            if n <= 8 {
                let mut x = f;
                loop {
                    if self.t.l(x, 3) == cle {
                        return Some(val_ent(self.t.l(x, 4)) as u32);
                    }
                    x = self.t.l(x, 2);
                    if x == 0 || self.t.l(x, 3) == 0 {
                        return None;
                    }
                }
            }
            let cap = (n * 2).next_power_of_two();
            t = self.t.vals(cap * 2, 0);
            let mut x = f;
            while x != 0 && self.t.l(x, 3) != 0 {
                self.poser(t, self.t.l(x, 3), self.t.l(x, 4));
                x = self.t.l(x, 2);
            }
            self.t.ev(f, 8, t);
        }
        let cap = self.t.l(t, 1) as usize / 2;
        let mut i = self.hache(cle) & (cap - 1);
        loop {
            let c = self.t.l(t, 2 + 2 * i);
            if c == cle {
                return Some(val_ent(self.t.l(t, 3 + 2 * i)) as u32);
            }
            if c == 0 {
                return None;
            }
            i = (i + 1) & (cap - 1);
        }
    }
    fn poser(&mut self, t: R, cle: R, v: V) {
        let cap = self.t.l(t, 1) as usize / 2;
        let mut i = self.hache(cle) & (cap - 1);
        while self.t.l(t, 2 + 2 * i) != 0 {
            i = (i + 1) & (cap - 1);
        }
        self.t.ev(t, 2 + 2 * i, cle);
        self.t.e(t, 3 + 2 * i, v);
    }
    /// Forme atteinte en ajoutant `cle`.
    pub fn transition(&mut self, f: R, cle: R, dr: u32) -> R {
        let n = self.nombre(f);
        let tr = self.t.l(f, 7);
        let ok = |t: &Tas, x: R| t.l(x, 3) == cle && val_ent(t.l(x, 4)) as u32 & !CASE == dr;
        let mut place = None;
        if tr != 0 {
            if self.t.sorte(tr) == k::FORME {
                if ok(&self.t, tr) {
                    return tr;
                }
            } else {
                for i in 0..self.t.l(tr, 1) as usize {
                    let x = self.t.l(tr, 2 + i);
                    if x == 0 {
                        place = Some(i);
                        break;
                    }
                    if ok(&self.t, x) {
                        return x;
                    }
                }
            }
        }
        let (p, l) = (self.t.l(f, 1), self.lignes(f));
        let r = self.forme(p, f, cle, n | dr, n + 1, l);
        let h = self.t.l(r, 0);
        self.t.e(r, 0, h | self.t.l(f, 0) & SPECIALE | if dr & !CACHEE != 0 { SPECIALE } else { 0 });
        if tr == 0 {
            self.t.ev(f, 7, r);
        } else if let Some(i) = place {
            self.t.ev(tr, 2 + i, r);
        } else {
            let (anc, m) = if self.t.sorte(tr) == k::FORME { (0, 1) } else { (tr, self.t.l(tr, 1)) };
            // Au-delà, l'objet sert de dictionnaire : la forme n'est plus partagée.
            if m < 64 {
                let v = self.t.vals((m * 2).max(4), 0);
                if anc == 0 {
                    self.t.e(v, 2, tr);
                } else {
                    (0..m as usize).for_each(|i| self.t.e(v, 2 + i, self.t.l(anc, 2 + i)));
                }
                self.t.e(v, 2 + m as usize, r);
                self.t.ev(f, 7, v);
            }
        }
        r
    }
    /// Clés énumérables, dans l'ordre du langage : VALS partagé, à ne pas modifier.
    pub fn cles(&mut self, f: R) -> R {
        let dico = self.t.l(f, 0) & DICO != 0;
        let c = self.t.l(f, 9);
        if c != 0 && !dico {
            return c;
        }
        let mut l = vec![];
        if dico {
            for i in 0..self.nombre(f) as usize {
                let c = self.t.l(self.t.l(f, 9), 2 + i);
                if self.chercher(f, c).is_some_and(|x| x & CACHEE == 0) {
                    l.push(c)
                }
            }
        } else {
            let mut x = f;
            while x != 0 && self.t.l(x, 3) != 0 {
                if val_ent(self.t.l(x, 4)) as u32 & CACHEE == 0 {
                    l.push(self.t.l(x, 3));
                }
                x = self.t.l(x, 2);
            }
            l.reverse();
        }
        l.retain(|&c| self.t.sorte(c) != k::SYM);
        let ix = |c: R| self.indice(c);
        if l.iter().any(|&c| ix(c).is_some()) {
            l.sort_by_key(|&c| ix(c).map_or(u64::MAX, |i| i as u64));
        }
        let r = self.t.vals(l.len() as u32, 0);
        l.iter().enumerate().for_each(|(i, &c)| self.t.e(r, 2 + i, c));
        if !dico {
            self.t.ev(f, 9, r);
        }
        r
    }
    /// Texte en écriture canonique d'indice.
    pub fn indice(&self, c: R) -> Option<u32> {
        if self.t.sorte(c) != k::T8 {
            return None;
        }
        let b = self.t.oct(c);
        if b.is_empty() || b.len() > 10 || (b[0] == b'0' && b.len() > 1) || !b.iter().all(u8::is_ascii_digit) {
            return None;
        }
        std::str::from_utf8(b).ok()?.parse().ok().filter(|&i| i != u32::MAX)
    }

    // ---- objets ----
    #[inline(always)]
    pub fn objet_de(&mut self, f: R) -> R {
        let n = self.lignes(f) as usize;
        let r = self.t.neuf(k::OBJ, 3 + n);
        self.t.e(r, 1, f);
        self.t.e(r, 2, 0);
        for i in 0..n {
            self.t.e(r, 3 + i, INDEF);
        }
        r
    }
    pub fn objet(&mut self) -> R {
        self.objet_de(self.rac[rac::FORMES + 4])
    }
    pub fn tableau(&mut self, cap: u32) -> R {
        let e = if cap == 0 { 0 } else { self.t.vals(cap, TROU) };
        let r = self.t.neuf(k::TAB, 6);
        self.t.e(r, 1, self.rac[rac::F_TAB]);
        self.t.e(r, 2, 0);
        self.t.e(r, 3, e);
        self.t.e(r, 4, 0);
        self.t.e(r, 5, 0);
        r
    }
    #[inline(always)]
    pub fn pousser(&mut self, a: R, v: V) {
        let n = self.t.l(a, 4);
        let e = self.t.l(a, 3);
        let e = if e == 0 || n >= self.t.l(e, 1) { self.agrandir(a, n + 1) } else { e };
        self.t.ev(e, 2 + n as usize, v);
        self.t.e(a, 4, n + 1);
    }
    #[inline(never)]
    fn agrandir(&mut self, a: R, min: u32) -> R {
        let e = self.t.l(a, 3);
        let cap = if e == 0 { 0 } else { self.t.l(e, 1) };
        let n = self.t.vals((cap + cap / 2 + 4).max(min), TROU);
        for i in 0..cap as usize {
            let v = self.t.l(e, 2 + i);
            self.t.ev(n, 2 + i, v);
        }
        self.t.ev(a, 3, n);
        n
    }
    pub fn mettre_el(&mut self, a: R, i: u32, v: V) {
        let e = self.t.l(a, 3);
        let e = if e == 0 || i >= self.t.l(e, 1) { self.agrandir(a, i + 1) } else { e };
        self.t.ev(e, 2 + i as usize, v);
        if i >= self.t.l(a, 4) {
            self.t.e(a, 4, i + 1);
        }
    }
    #[inline(always)]
    pub fn el(&self, a: R, i: u32) -> V {
        if i < self.t.l(a, 4) {
            let e = self.t.l(a, 3);
            if i < self.t.l(e, 1) {
                return self.t.l(e, 2 + i as usize);
            }
        }
        TROU
    }
    #[inline(always)]
    pub fn lire_case(&self, o: R, lignes: u32, c: u32) -> V {
        if c < lignes { self.t.l(o, 3 + c as usize) } else { self.t.l(self.t.l(o, 2), 2 + (c - lignes) as usize) }
    }
    #[inline(always)]
    pub fn ecrire_case(&mut self, o: R, lignes: u32, c: u32, v: V) {
        if c < lignes {
            return self.t.ev(o, 3 + c as usize, v);
        }
        let i = c - lignes;
        let d = self.t.l(o, 2);
        let cap = if d == 0 { 0 } else { self.t.l(d, 1) };
        let d = if i >= cap {
            let n = self.t.vals((cap + cap / 2).max(i + 1).max(4), INDEF);
            for j in 0..cap as usize {
                let v = self.t.l(d, 2 + j);
                self.t.ev(n, 2 + j, v);
            }
            self.t.ev(o, 2, n);
            n
        } else {
            d
        };
        self.t.ev(d, 2 + i as usize, v);
    }
    /// Propriété propre d'un objet.
    pub fn propre(&mut self, o: R, cle: R) -> Option<V> {
        let f = self.t.l(o, 1);
        let c = self.chercher(f, cle)?;
        Some(self.lire_case(o, self.lignes(f), c & CASE))
    }
    pub fn definir(&mut self, o: R, cle: R, v: V, dr: u32) {
        if self.t.l(o, 0) & GLOBAL != 0 && dr & ACCES == 0 && self.t.sorte(cle) != k::SYM && self.case(self.t.l(o, 1), cle).is_none() {
            let n = self.rust(cle);
            if self.multi {
                // La variable est celle du royaume dont `o` est l'objet global.
                let (avant, r) = (self.courant, self.royaume_global(o));
                self.vers_royaume(r);
                self.global(&n, v);
                self.vers_royaume(avant);
                return;
            }
            return self.global(&n, v);
        }
        self.sur_objet(o, cle, v, dr)
    }
    /// Propriété écrite dans la forme de l'objet, `globalThis` compris.
    #[inline(always)]
    fn sur_objet(&mut self, o: R, cle: R, v: V, dr: u32) {
        let f = self.t.l(o, 1);
        let l = self.lignes(f);
        if let Some(c) = self.chercher(f, cle) {
            return self.ecrire_case(o, l, c & CASE, v);
        }
        if self.t.l(o, 0) & PROTO != 0 {
            self.epoque_proto += 1;
            self.indices_herites |= self.indice(cle).is_some();
        }
        let n = self.nombre(f);
        if self.t.l(f, 0) & DICO != 0 {
            self.ajouter_dico(f, cle, n | dr);
            self.marquer(f, dr);
        } else if n >= 200 {
            self.en_dico(o);
            let f = self.t.l(o, 1);
            self.ajouter_dico(f, cle, n | dr);
            self.marquer(f, dr);
        } else {
            let g = self.transition(f, cle, dr);
            self.t.ev(o, 1, g);
        }
        self.ecrire_case(o, l, n, v);
    }
    fn marquer(&mut self, f: R, dr: u32) {
        if dr & !CACHEE != 0 {
            let h = self.t.l(f, 0);
            self.t.e(f, 0, h | SPECIALE);
        }
    }
    /// `Object.defineProperty` : `v` est la valeur, ou la paire d'un accesseur ; `dr` les drapeaux complets.
    /// Un champ ne se définit ni sur une propriété figée, ni en ajout sur un objet fermé.
    fn peut_definir(&mut self, o: R, cle: R) -> Res {
        let f = self.t.l(o, 1);
        if self.case(f, cle).is_some_and(|c| c & FIXE != 0) || self.t.l(o, 0) & INEXT != 0 && !self.a_propre(o, cle) {
            let c = self.rust_cle(cle);
            return Err(self.erreur(&format!("TypeError: Cannot define property {c}")));
        }
        Ok(INDEF)
    }
    pub fn redefinir(&mut self, o: R, cle: R, v: V, dr: u32) {
        let f = self.t.l(o, 1);
        let Some(c) = self.chercher(f, cle) else {
            // Une globale aux attributs particuliers est gardée avec eux.
            return if dr != 0 && self.t.l(o, 0) & GLOBAL != 0 { self.sur_objet(o, cle, v, dr) } else { self.definir(o, cle, v, dr) };
        };
        if self.t.l(o, 0) & PROTO != 0 {
            self.epoque_proto += 1;
        }
        if c & !CASE != dr {
            if self.t.l(f, 0) & DICO == 0 && self.nombre(f) <= 64 {
                self.refaire(o, |x, d| if x == cle { dr } else { d });
                let l = self.lignes(self.t.l(o, 1));
                return self.ecrire_case(o, l, c & CASE, v);
            }
            if self.t.l(f, 0) & DICO == 0 {
                self.en_dico(o);
            }
            let f = self.t.l(o, 1);
            let t = self.t.l(f, 8);
            let cap = self.t.l(t, 1) as usize / 2;
            let mut i = self.hache(cle) & (cap - 1);
            while self.t.l(t, 2 + 2 * i) != cle {
                i = (i + 1) & (cap - 1);
            }
            self.t.e(t, 3 + 2 * i, ent((c & CASE | dr) as i32));
            self.marquer(f, dr);
        }
        let l = self.lignes(self.t.l(o, 1));
        self.ecrire_case(o, l, c & CASE, v);
    }
    /// Mêmes propriétés, autres drapeaux ; la forme obtenue reste partagée.
    pub fn refaire(&mut self, o: R, dr: impl Fn(R, u32) -> u32) {
        let f = self.t.l(o, 1);
        if self.t.l(f, 0) & DICO != 0 {
            let t = self.t.l(f, 8);
            for i in 0..self.t.l(t, 1) as usize / 2 {
                let c = self.t.l(t, 2 + 2 * i);
                if c != 0 {
                    let x = val_ent(self.t.l(t, 3 + 2 * i)) as u32;
                    let d = dr(c, x & !CASE);
                    self.t.e(t, 3 + 2 * i, ent((x & CASE | d) as i32));
                    self.marquer(f, d);
                }
            }
            return;
        }
        let mut l = vec![];
        let mut x = f;
        while self.t.l(x, 3) != 0 {
            l.push((self.t.l(x, 3), val_ent(self.t.l(x, 4)) as u32 & !CASE));
            x = self.t.l(x, 2);
        }
        let g = l.into_iter().rev().fold(x, |g, (c, d)| self.transition(g, c, dr(c, d)));
        self.t.ev(o, 1, g);
    }
    pub fn changer_proto(&mut self, o: R, p: V) {
        let f = self.t.l(o, 1);
        if self.t.l(f, 1) == p {
            return;
        }
        if self.t.l(o, 0) & PROTO != 0 {
            self.epoque_proto += 1;
        }
        let g = self.forme_racine(p, self.lignes(f));
        if self.t.l(f, 0) & DICO != 0 {
            return self.t.ev(f, 1, p);
        }
        let mut l = vec![];
        let mut x = f;
        while x != 0 && self.t.l(x, 3) != 0 {
            l.push((self.t.l(x, 3), val_ent(self.t.l(x, 4)) as u32 & !CASE));
            x = self.t.l(x, 2);
        }
        let g = l.into_iter().rev().fold(g, |g, (c, dr)| self.transition(g, c, dr));
        self.t.ev(o, 1, g);
    }
    /// Forme propre à cet objet, table et liste des clés tenues à jour sur place.
    pub fn en_dico(&mut self, o: R) {
        let f = self.t.l(o, 1);
        let mut l = vec![];
        let mut x = f;
        while x != 0 && self.t.l(x, 3) != 0 {
            l.push((self.t.l(x, 3), self.t.l(x, 4)));
            x = self.t.l(x, 2);
        }
        l.reverse();
        self.dico(o, l);
    }
    fn dico(&mut self, o: R, l: Vec<(R, V)>) {
        let f = self.t.l(o, 1);
        let n = l.len() as u32;
        let g = self.forme(self.t.l(f, 1), 0, 0, 0, n, self.lignes(f));
        let h = self.t.l(g, 0);
        self.t.e(g, 0, h | DICO | self.t.l(f, 0) & SPECIALE);
        let t = self.t.vals((n * 4 + 8).next_power_of_two() * 2, 0);
        let c = self.t.vals(n * 2 + 8, 0);
        for (i, (cle, case)) in l.into_iter().enumerate() {
            self.poser(t, cle, case);
            self.t.e(c, 2 + i, cle);
        }
        self.t.ev(g, 8, t);
        self.t.ev(g, 9, c);
        self.t.ev(o, 1, g);
    }
    fn ajouter_dico(&mut self, f: R, cle: R, case: u32) {
        let n = self.nombre(f);
        let mut t = self.t.l(f, 8);
        if (n + 1) * 4 > self.t.l(t, 1) {
            let g = self.t.vals(self.t.l(t, 1) * 2, 0);
            for i in 0..self.t.l(t, 1) as usize / 2 {
                if self.t.l(t, 2 + 2 * i) != 0 {
                    self.poser(g, self.t.l(t, 2 + 2 * i), self.t.l(t, 3 + 2 * i));
                }
            }
            self.t.ev(f, 8, g);
            t = g;
        }
        self.poser(t, cle, ent(case as i32));
        let mut c = self.t.l(f, 9);
        if n >= self.t.l(c, 1) {
            let g = self.t.vals(n * 2, 0);
            (0..n as usize).for_each(|i| self.t.ev(g, 2 + i, self.t.l(c, 2 + i)));
            self.t.ev(f, 9, g);
            c = g;
        }
        self.t.ev(c, 2 + n as usize, cle);
        self.t.e(f, 5, ent(n as i32 + 1));
    }
    /// Faux si la propriété ne peut pas partir.
    pub fn supprimer(&mut self, o: R, cle: R) -> bool {
        if self.t.sorte(o) == k::VUE && self.t.l(o, 6) != vues::DATAVIEW {
            if let Some(n) = vues::numerique(self, cle) {
                return vues::rang(self, o, n).is_none();
            }
        }
        if self.t.l(o, 0) & GLOBAL != 0 && self.t.sorte(cle) != k::SYM {
            let n = self.rust(cle);
            if let Some(&i) = self.index.get(&n) {
                if self.globales_fixes.contains(&i) && self.t.l(self.glob_de(o), 2 + i as usize) != TROU {
                    return false;
                }
                self.t.e(self.glob_de(o), 2 + i as usize, TROU);
            }
        }
        if self.t.sorte(o) == k::TAB && self.t.l(o, 0) & ARGS != 0 && (cle == self.rac[rac::A_LENGTH] || cle == self.rac[rac::S_ITER]) {
            self.detacher(o);
        }
        let f = self.t.l(o, 1);
        // Le `prototype` pas encore créé d'une fonction ne s'efface pas plus que l'autre.
        let Some(c) = self.chercher(f, cle) else { return !(self.t.sorte(o) == k::FON && cle == self.rac[rac::A_PROTOTYPE] && self.a_propre(o, cle)) };
        if c & FIXE != 0 {
            return false;
        }
        if self.t.l(o, 0) & PROTO != 0 {
            self.epoque_proto += 1;
        }
        if self.t.l(f, 0) & DICO == 0 {
            self.en_dico(o);
        }
        let f = self.t.l(o, 1);
        let li = self.lignes(f);
        // Cases resserrées : la forme est refaite sans la clé.
        let (mut l, mut v) = (vec![], vec![]);
        for i in 0..self.nombre(f) as usize {
            let c = self.t.l(self.t.l(f, 9), 2 + i);
            if c != cle {
                let x = self.chercher(f, c).unwrap();
                v.push(self.lire_case(o, li, x & CASE));
                l.push((c, ent((l.len() as u32 | x & !CASE) as i32)));
            }
        }
        self.dico(o, l);
        for (i, v) in v.into_iter().enumerate() {
            self.ecrire_case(o, li, i as u32, v);
        }
        true
    }

    // ---- conversions ----
    #[inline(always)]
    pub fn vrai(&self, v: V) -> bool {
        if est_ent(v) {
            return v != ent(0);
        }
        if !est_ref(v) {
            return v == VRAI;
        }
        match self.t.sorte(v) {
            k::FON => self.t.l(v, 0) & DDA == 0,
            k::T8 | k::T16 | k::CORDE | k::BIG => self.t.l(v, 1) != 0,
            k::NUM => {
                let x = self.t.lire_reel(v);
                x != 0.0 && !x.is_nan()
            }
            _ => true,
        }
    }
    #[inline]
    pub fn reel_de(&self, v: V) -> Option<f64> {
        if est_ent(v) {
            Some(val_ent(v) as f64)
        } else if self.t.est(v, k::NUM) {
            Some(self.t.lire_reel(v))
        } else {
            None
        }
    }
    pub fn num(&mut self, v: V) -> Result<f64, ()> {
        if let Some(x) = self.reel_de(v) {
            return Ok(x);
        }
        Ok(match v {
            INDEF | TROU => f64::NAN,
            NUL | FAUX => 0.0,
            VRAI => 1.0,
            _ if self.t.est_texte(v) => {
                let s = self.rust(v);
                let s = s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
                if s.is_empty() {
                    0.0
                } else if let Some((h, b)) = [("0x", 16), ("0X", 16), ("0b", 2), ("0B", 2), ("0o", 8), ("0O", 8)].iter().find_map(|x| s.strip_prefix(x.0).map(|h| (h, x.1))) {
                    if h.is_empty() || !h.chars().all(|c| c.is_digit(b)) { f64::NAN } else { h.chars().fold(0.0, |a, c| a * b as f64 + c.to_digit(b).unwrap() as f64) }
                } else if s.ends_with("Infinity") {
                    match s { "Infinity" | "+Infinity" => f64::INFINITY, "-Infinity" => f64::NEG_INFINITY, _ => f64::NAN }
                } else if s.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-')) {
                    s.parse().unwrap_or(f64::NAN)
                } else {
                    f64::NAN
                }
            }
            _ if self.t.sorte(v) == k::SYM => return Err(self.erreur("TypeError: Cannot convert a Symbol value to a number")),
            _ if self.t.sorte(v) == k::BIG => return Err(self.erreur("TypeError: Cannot convert a BigInt value to a number")),
            _ => {
                let p = self.primitif(v, 1)?;
                return self.num(p);
            }
        })
    }
    pub fn i32_de(x: f64) -> i32 {
        let i = x as i64;
        if i as f64 == x {
            return i as i32;
        }
        if !x.is_finite() {
            return 0;
        }
        (x.trunc() % 4294967296.0) as i64 as i32
    }
    pub fn txt_ent(&mut self, i: i32) -> R {
        let mut b = [0u8; 12];
        let (mut p, mut n) = (12, i.unsigned_abs());
        loop {
            p -= 1;
            b[p] = b'0' + (n % 10) as u8;
            n /= 10;
            if n == 0 {
                break;
            }
        }
        if i < 0 {
            p -= 1;
            b[p] = b'-';
        }
        self.t.texte8(&b[p..])
    }
    /// `String(v)` pour les valeurs simples ; tableaux par `join`, autres objets par leur étiquette.
    pub fn txt(&mut self, v: V) -> Res {
        if est_ent(v) {
            return Ok(self.txt_ent(val_ent(v)));
        }
        Ok(match v {
            INDEF | TROU => self.rac[rac::TYPES],
            NUL => self.rac[rac::T_NUL],
            VRAI => self.rac[rac::T_VRAI],
            FAUX => self.rac[rac::T_FAUX],
            _ => match self.t.sorte(v) {
                k::T8 | k::T16 | k::CORDE => v,
                k::NUM => {
                    let s = ecrire_nombre(self.t.lire_reel(v));
                    self.t.texte(&s)
                }
                k::SYM => return Err(self.erreur("TypeError: Cannot convert a Symbol value to a string")),
                k::BIG => return grand::texte(self, v),
                sorte => {
                    // Une valeur interne du moteur ne devrait pas arriver ici : une erreur, pas une récursion sans fin.
                    if !self.t.est_objet(v) {
                        return Err(self.erreur(&format!("TypeError: valeur interne {sorte} non convertible en texte")));
                    }
                    let p = self.primitif(v, 2)?;
                    return self.txt(p);
                }
            },
        })
    }
    /// Valeur simple d'un objet ; `pour` : 0 indifférent, 1 nombre, 2 texte.
    pub fn primitif(&mut self, v: V, pour: u8) -> Res {
        if !self.t.est_objet(v) {
            return Ok(v);
        }
        let f = self.lire(v, self.rac[rac::S_PRIM])?;
        if !matches!(f, INDEF | NUL) {
            let s = self.nom(["default", "number", "string"][pour as usize]);
            let r = self.appeler(f, v, &[s])?;
            if self.t.est_objet(r) {
                return Err(self.erreur("TypeError: Cannot convert object to primitive value"));
            }
            return Ok(r);
        }
        let l = [rac::A_VALUEOF, rac::A_TOSTRING];
        for i in if pour == 2 { [1, 0] } else { [0, 1] } {
            let f = self.lire(v, self.rac[l[i]])?;
            if self.appelable(f) {
                let r = self.appeler(f, v, &[])?;
                if !self.t.est_objet(r) {
                    return Ok(r);
                }
            }
        }
        Err(self.erreur("TypeError: Cannot convert object to primitive value"))
    }
    pub fn appelable(&self, f: V) -> bool {
        self.t.est(f, k::FON) || (self.t.est(f, k::PROXY) && self.appelable(self.t.l(f, 3)))
    }
    /// Texte JavaScript → Rust.
    pub fn rust(&mut self, r: V) -> String {
        if !self.t.est_texte(r) {
            return match self.txt(r) {
                Ok(t) => self.rust(t),
                Err(()) => "?".into(),
            };
        }
        let r = self.t.plat(r);
        if self.t.sorte(r) == k::T8 {
            let o = self.t.oct(r);
            // SAFETY : de l'ASCII est de l'UTF-8.
            if o.is_ascii() { unsafe { String::from_utf8_unchecked(o.to_vec()) } } else { o.iter().map(|&b| b as char).collect() }
        } else { String::from_utf16_lossy(self.t.uni(r)) }
    }
    /// Clé de propriété : atome ou symbole.
    #[inline(always)]
    pub fn cle(&mut self, v: V) -> Result<R, ()> {
        if est_ref(v) {
            if self.t.l(v, 0) & ATOME != 0 || self.t.sorte(v) == k::SYM {
                return Ok(v);
            }
        }
        let mut v = v;
        if self.t.est_objet(v) {
            v = self.primitif(v, 2)?;
            if self.t.est(v, k::SYM) {
                return Ok(v);
            }
        }
        let s = self.txt(v)?;
        Ok(self.t.atome(s))
    }
    /// Lève une erreur ; le début du message en donne la classe.
    pub fn erreur(&mut self, m: &str) {
        let (c, s) = m.split_once(": ").unwrap_or(("Error", m));
        let p = ERREURS.iter().position(|x| *x == c).map_or(rac::P_ERR, |i| rac::P_ERRS + i);
        let s = self.t.texte(if p == rac::P_ERR && c != "Error" { m } else { s });
        let o = self.objet_erreur(self.rac[p], s);
        self.rac[rac::LEVE] = o;
    }
    pub fn objet_erreur(&mut self, proto: V, message: V) -> R {
        let f = self.forme_racine(proto, 2);
        let o = self.objet_de(f);
        let mut l = String::new();
        for i in (0..self.cadres.len()).rev().take(12) {
            let c = self.cadres[i];
            if c.genre == Genre::Js && c.code != 0 {
                let n = self.t.l(c.code, 6);
                let n = if self.t.est_texte(n) { self.rust(n) } else { String::new() };
                l += &format!("\n    at {}", if n.is_empty() { "<anonyme>" } else { &n });
            }
        }
        let n = self.lire(proto, self.rac[rac::A_NAME]).unwrap_or(INDEF);
        let n = if self.t.est_texte(n) { self.rust(n) } else { "Error".into() };
        let s = if message == INDEF || self.t.est_objet(message) { String::new() } else { self.rust(message) };
        let e = self.t.texte(&format!("{n}{}{s}{l}", if s.is_empty() { "" } else { ": " }));
        self.definir(o, self.rac[rac::S_PILE], e, CACHEE);
        if message != INDEF {
            self.definir(o, self.rac[rac::A_MESSAGE], message, CACHEE);
        }
        o
    }
    fn dda(&self, v: V) -> bool {
        self.t.est(v, k::FON) && self.t.l(v, 0) & DDA != 0
    }
    pub fn type_de(&self, v: V) -> usize {
        if est_ent(v) {
            return 3;
        }
        match v {
            INDEF | TROU => 0,
            NUL => 1,
            VRAI | FAUX => 2,
            _ => match self.t.sorte(v) {
                k::T8 | k::T16 | k::CORDE => 4,
                k::NUM => 3,
                k::SYM => 5,
                k::FON if self.t.l(v, 0) & DDA != 0 => 0,
                k::FON => 6,
                k::BIG => 7,
                k::PROXY if self.appelable(v) => 6,
                _ => 1,
            },
        }
    }
    #[inline(always)]
    pub fn strict(&mut self, a: V, b: V) -> bool {
        if a == b {
            return est_ent(a) || !self.t.est(a, k::NUM) || !self.t.lire_reel(a).is_nan();
        }
        // Deux valeurs différentes ne peuvent être égales que si toutes deux sont des cellules… ou 0 et -0.
        if !est_ref(a) || !est_ref(b) {
            return (a == ent(0) && self.t.est(b, k::NUM) && self.t.lire_reel(b) == 0.0) || (b == ent(0) && self.t.est(a, k::NUM) && self.t.lire_reel(a) == 0.0);
        }
        self.strict_lent(a, b)
    }
    #[inline(never)]
    fn strict_lent(&mut self, a: V, b: V) -> bool {
        if self.t.est_texte(a) && self.t.est_texte(b) {
            if self.t.l(a, 1) != self.t.l(b, 1) || (self.t.l(a, 0) & self.t.l(b, 0) & ATOME != 0) {
                return false;
            }
            let (a, b) = (self.t.plat(a), self.t.plat(b));
            return self.t.memes(a, b);
        }
        match (self.reel_de(a), self.reel_de(b)) {
            (Some(x), Some(y)) => x == y,
            _ => self.t.est(a, k::BIG) && self.t.est(b, k::BIG) && grand::memes(&self.t, a, b),
        }
    }
    fn laxiste(&mut self, a: V, b: V) -> Result<bool, ()> {
        let rien = |v: V| matches!(v, NUL | INDEF);
        if rien(a) && self.dda(b) || rien(b) && self.dda(a) {
            return Ok(true);
        }
        if rien(a) || rien(b) {
            return Ok(rien(a) && rien(b));
        }
        if self.type_de(a) == self.type_de(b) || (self.t.est_objet(a) && self.t.est_objet(b)) {
            return Ok(self.strict(a, b));
        }
        if self.t.est_objet(a) || self.t.est_objet(b) {
            let (a, b) = (self.primitif(a, 0)?, self.primitif(b, 0)?);
            return self.laxiste(a, b);
        }
        if self.t.est(a, k::SYM) || self.t.est(b, k::SYM) {
            return Ok(false);
        }
        if self.t.est(a, k::BIG) || self.t.est(b, k::BIG) {
            return grand::egal(self, a, b);
        }
        Ok(self.num(a)? == self.num(b)?)
    }
    pub fn comparer(&mut self, a: V, b: V) -> Result<Option<std::cmp::Ordering>, ()> {
        if est_ent(a) && est_ent(b) {
            return Ok(Some((a as i32).cmp(&(b as i32))));
        }
        let (a, b) = (self.primitif(a, 1)?, self.primitif(b, 1)?);
        if self.t.est_texte(a) && self.t.est_texte(b) {
            let (a, b) = (self.t.plat(a), self.t.plat(b));
            if self.t.sorte(a) == k::T8 && self.t.sorte(b) == k::T8 {
                return Ok(Some(self.t.oct(a).cmp(self.t.oct(b))));
            }
            let u = |t: &Tas, r: R| if t.sorte(r) == k::T8 { t.oct(r).iter().map(|&c| c as u16).collect() } else { t.uni(r).to_vec() };
            return Ok(Some(u(&self.t, a).cmp(&u(&self.t, b))));
        }
        if self.t.est(a, k::BIG) || self.t.est(b, k::BIG) {
            return grand::comparer(self, a, b);
        }
        Ok(self.num(a)?.partial_cmp(&self.num(b)?))
    }

    // ---- propriétés ----
    pub fn proto_de(&self, v: V) -> V {
        if est_ent(v) {
            return self.rac[rac::P_NUM];
        }
        if !est_ref(v) {
            return if matches!(v, VRAI | FAUX) { self.rac[rac::P_BOOL] } else { NUL };
        }
        match self.t.sorte(v) {
            k::PROXY => self.proto_de(self.t.l(v, 3)),
            s if s <= k::PROXY => self.t.l(self.t.l(v, 1), 1),
            k::T8 | k::T16 | k::CORDE => self.rac[rac::P_TXT],
            k::NUM => self.rac[rac::P_NUM],
            k::BIG => self.rac[rac::P_BIG],
            _ => self.rac[rac::P_SYM],
        }
    }
    /// Case de `cle` dans `f`, par la table commune.
    #[inline(always)]
    pub fn case(&mut self, f: R, cle: R) -> Option<u32> {
        let i = ((f >> 3) ^ (cle >> 3).wrapping_mul(31)) as usize & 1023;
        let e = self.mega[i];
        if e.0 == f && e.1 == cle {
            return (e.2 != u32::MAX).then_some(e.2);
        }
        let c = self.chercher(f, cle);
        if self.t.l(f, 0) & DICO == 0 {
            self.mega[i] = (f, cle, c.unwrap_or(u32::MAX));
        }
        c
    }
    /// Cherche `cle` le long des prototypes, sans rien appeler.
    pub fn trouver(&mut self, o: V, cle: R) -> Trouve {
        let mut x = o;
        if !self.t.est_objet(o) {
            if self.t.est_texte(o) {
                if cle == self.rac[rac::A_LENGTH] {
                    return Trouve::Valeur(ent(self.t.l(o, 1) as i32));
                }
                if let Some(i) = self.indice(cle).filter(|&i| i < self.t.l(o, 1)) {
                    return Trouve::Valeur(self.caractere(o, i));
                }
            }
            x = self.proto_de(o);
        }
        while est_ref(x) && x != 0 {
            if let Some(t) = self.trouver_propre(x, cle) {
                return t;
            }
            x = self.t.l(self.t.l(x, 1), 1);
        }
        Trouve::Absent
    }
    /// Propriété propre d'un objet, quelle que soit sa sorte.
    #[inline]
    pub fn trouver_propre(&mut self, x: R, cle: R) -> Option<Trouve> {
        let h = self.t.l(x, 0);
        if h as u8 != k::OBJ {
            // Une clé numérique d'un tableau typé ne se cherche jamais sur les prototypes.
            if h as u8 == k::VUE && self.t.l(x, 6) != vues::DATAVIEW {
                if let Some(n) = vues::numerique(self, cle) {
                    return Some(Trouve::Valeur(vues::lire_el(self, x, n)));
                }
            }
            if h as u8 == k::PROXY && !self.prive(cle) {
                return Some(Trouve::Proxy(x));
            }
            if let Some(v) = self.speciale(x, cle) {
                return Some(Trouve::Valeur(v));
            }
        } else if h & EMBALLE != 0 && self.indice(cle).is_some() {
            if let Some(v) = self.caractere_emballe(x, cle) {
                return Some(Trouve::Valeur(v));
            }
        } else if h & GLOBAL != 0 && self.t.sorte(cle) != k::SYM {
            let n = self.rust(cle);
            if let Some(&i) = self.index.get(&n) {
                let v = self.t.l(self.glob_de(x), 2 + i as usize);
                if v != TROU {
                    return Some(Trouve::Valeur(v));
                }
            }
        }
        let f = self.t.l(x, 1);
        let c = self.case(f, cle)?;
        let v = self.lire_case(x, self.lignes(f), c & CASE);
        Some(if c & ACCES != 0 { Trouve::Lecteur(self.t.l(v, 2)) } else { Trouve::Valeur(v) })
    }
    pub fn prive(&self, cle: R) -> bool {
        self.t.sorte(cle) == k::SYM && self.t.l(cle, 3) & 1 != 0
    }
    /// Lecture ; `MARQUE` si `acces` doit être appelé pour l'obtenir.
    pub fn lire_(&mut self, o: V, cle: R) -> Res {
        if matches!(o, INDEF | NUL | TROU) {
            let (c, q) = (self.rust_cle(cle), if o == NUL { "null" } else { "undefined" });
            return Err(self.erreur(&format!("TypeError: Cannot read properties of {q} (reading '{c}')")));
        }
        let mut x = o;
        loop {
            match self.trouver(x, cle) {
                Trouve::Valeur(v) => return Ok(v),
                Trouve::Absent if self.manquer(cle) => return Err(self.prive_absent()),
                Trouve::Absent => return Ok(INDEF),
                Trouve::Lecteur(INDEF) if self.manquer(cle) => {
                    return Err(self.erreur("TypeError: Private accessor was defined without a getter"));
                }
                Trouve::Lecteur(INDEF) => return Ok(INDEF),
                Trouve::Lecteur(f) => {
                    self.acces = (f, o, [0; 4], 0);
                    return Ok(MARQUE);
                }
                Trouve::Proxy(p) => {
                    let (c, g) = self.proxy(p)?;
                    let f = self.lire(g, self.rac[rac::A_GET])?;
                    if f == INDEF || f == NUL {
                        x = c;
                        continue;
                    }
                    // Cible à propriété figée (rare) : le résultat du piège est vérifié.
                    if !self.t.est(c, k::PROXY) {
                        if let Some((w, dr)) = objets::descripteur(self, c, cle)?.filter(|d| d.1 & FIXE != 0) {
                            let r = self.appeler(f, g, &[c, cle, o])?;
                            let faux = if dr & ACCES != 0 { self.t.l(w, 2) == INDEF && r != INDEF } else { dr & LECTURE != 0 && !objets::meme_valeur(self, r, w) };
                            if faux {
                                return Err(self.erreur("TypeError: 'get' on proxy: trap returned a different value for a frozen property"));
                            }
                            return Ok(r);
                        }
                    }
                    self.acces = (f, g, [c, cle, o, 0], 3);
                    return Ok(MARQUE);
                }
            }
        }
    }
    /// Nom privé de classe, qui doit exister (voir `symbole_cache` pour les autres).
    fn manquer(&self, cle: R) -> bool {
        self.t.sorte(cle) == k::SYM && self.t.l(cle, 3) == 1
    }
    #[cold]
    fn prive_absent(&mut self) {
        self.erreur("TypeError: Cannot access private member from an object whose class did not declare it")
    }
    /// Cible et gestionnaire.
    pub fn proxy(&mut self, p: R) -> Result<(V, V), ()> {
        if self.t.l(p, 4) == NUL {
            return Err(self.erreur("TypeError: Cannot perform operation on a revoked proxy"));
        }
        Ok((self.t.l(p, 3), self.t.l(p, 4)))
    }
    pub fn lire(&mut self, o: V, cle: R) -> Res {
        let v = self.lire_(o, cle)?;
        if v == MARQUE { self.jouer() } else { Ok(v) }
    }
    /// `nom` d'un texte du programme, retenu jusqu'au prochain ramassage.
    pub fn nom_fixe(&mut self, n: &'static str) -> R {
        let i = (n.as_ptr() as usize ^ n.len()) & 15;
        let (p, l, r) = self.fixes[i];
        if (p, l) == (n.as_ptr() as usize, n.len()) {
            return r;
        }
        let r = self.nom(n);
        self.fixes[i] = (n.as_ptr() as usize, n.len(), r);
        r
    }
    pub fn lire_nom(&mut self, o: V, n: &str) -> Res {
        let c = self.nom(n);
        self.lire(o, c)
    }
    /// Lance l'appel décrit par `acces`.
    pub fn jouer(&mut self) -> Res {
        let (f, c, a, n) = self.acces;
        self.appeler(f, c, &a[..n as usize])
    }
    /// Appelle une fonction depuis Rust. Aucun ramassage n'a lieu avant la fin : les références tenues
    /// par le code natif restent bonnes.
    pub fn appeler(&mut self, f: V, ceci: V, args: &[V]) -> Res {
        self.lancer_natif(f, ceci, args, 0)
    }
    pub fn construire(&mut self, f: V, args: &[V], nt: V) -> Res {
        self.lancer_natif(f, INDEF, args, nt)
    }
    fn lancer_natif(&mut self, f: V, ceci: V, args: &[V], nt: V) -> Res {
        let bas = self.cadres.last().map_or(0, |c| c.haut).max(self.bas_libre);
        let n = args.len() as u32;
        if (bas + n) as usize + 16 > PILE {
            return Err(self.erreur("RangeError: Maximum call stack size exceeded"));
        }
        self.pw(bas, f);
        self.pw(bas + 1, ceci);
        args.iter().enumerate().for_each(|(i, &v)| self.pw(bas + 2 + i as u32, v));
        let (libre, limite, fond, ne) = (self.bas_libre, self.t.limite, self.cadres.len(), self.essais.len());
        self.bas_libre = bas + n + 2;
        self.sans_gc += 1;
        if self.sans_gc > 400 {
            self.sans_gc -= 1;
            self.bas_libre = libre;
            return Err(self.erreur("RangeError: Maximum call stack size exceeded"));
        }
        self.t.limite = u32::MAX;
        let royaume = self.courant;
        let r = self.boucle_(bas, n, nt);
        if self.multi {
            self.vers_royaume(royaume);
        }
        if r.is_err() {
            self.cadres.truncate(fond);
            self.essais.truncate(ne);
        }
        self.sans_gc -= 1;
        self.bas_libre = libre;
        self.t.limite = if self.sans_gc > 0 { u32::MAX } else { limite };
        r
    }
    fn rust_cle(&mut self, c: R) -> String {
        if self.t.sorte(c) == k::SYM { let d = self.t.l(c, 2); format!("Symbol({})", if d == INDEF { String::new() } else { self.rust(d) }) } else { self.rust(c) }
    }
    pub fn caractere(&mut self, s: R, i: u32) -> V {
        let s = self.t.plat(s);
        if i >= self.t.l(s, 1) {
            return INDEF;
        }
        let c = if self.t.sorte(s) == k::T8 { self.t.oct(s)[i as usize] as u16 } else { self.t.uni(s)[i as usize] };
        let r = self.t.texte16(&[c]);
        self.t.atome(r)
    }
    /// Propriétés qui ne sont pas dans la forme : longueur et éléments d'un tableau, champs d'une fonction.
    fn caractere_emballe(&mut self, o: R, cle: R) -> Option<V> {
        let i = self.indice(cle)?;
        let s = self.propre(o, self.rac[rac::S_INTERNE])?;
        (self.t.est_texte(s) && i < self.t.l(s, 1)).then(|| self.caractere(s, i))
    }
    pub fn speciale(&mut self, o: R, cle: R) -> Option<V> {
        match self.t.sorte(o) {
            k::OBJ if self.t.l(o, 0) & EMBALLE != 0 => self.caractere_emballe(o, cle),
            k::VUE if self.t.l(o, 6) != vues::DATAVIEW => {
                let n = vues::numerique(self, cle)?;
                let i = vues::rang(self, o, n)?;
                Some(vues::element(self, o, i))
            }
            k::TAB => {
                if cle == self.rac[rac::A_LENGTH] {
                    return (self.t.l(o, 5) & LONGUEUR_PROPRE == 0).then(|| self.t.nombre(self.t.l(o, 4) as f64));
                }
                if self.t.l(o, 0) & ARGS != 0 && cle == self.rac[rac::S_ITER] && self.t.l(o, 5) & LONGUEUR_PROPRE == 0 {
                    return Some(self.rac[rac::ITER_TAB]);
                }
                let i = self.indice(cle)?;
                Some(self.el(o, i)).filter(|&v| v != TROU)
            }
            k::FON => {
                // Une fonction ordinaire non stricte a les siens, vides : ceux de `Function.prototype` lèvent.
                if (cle == self.rac[rac::A_CALLER] || cle == self.rac[rac::A_ARGUMENTS]) && !self.restreinte(o) && !est_ent(self.t.l(o, 3)) {
                    return Some(INDEF);
                }
                if cle == self.rac[rac::A_PROTOTYPE] {
                    let c = self.t.l(o, 3);
                    if est_ent(c) || { let d = val_ent(self.t.l(c, 5)) as u32; d & (F_FLECHE | F_METHODE | F_ASYNC) != 0 && d & F_GEN == 0 } {
                        return None;
                    }
                    return Some(self.prototype(o));
                }
                if (cle == self.rac[rac::A_NAME] || cle == self.rac[rac::A_LENGTH]) && self.t.l(o, 0) & POSEE == 0 {
                    let c = self.t.l(o, 3);
                    if self.propre(o, cle).is_some() {
                        return None;
                    }
                    if est_ent(c) {
                        // Les fonctions `resolve` et `reject` d'une promesse ont un nom vide.
                        if cle == self.rac[rac::A_NAME] {
                            return natif::NATIFS.get(val_ent(c) as usize).filter(|n| matches!(n.nom, "resoudre" | "rejeter")).map(|_| self.rac[rac::T_VIDE]);
                        }
                        return Some(ent(1));
                    }
                    return Some(if cle == self.rac[rac::A_NAME] { self.t.l(c, 6) } else { ent(val_ent(self.t.l(c, 4)) >> 24) });
                }
                None
            }
            _ => None,
        }
    }
    /// `name` et `length` d'une fonction sont calculés tant que rien ne les touche ; avant d'écrire,
    /// de redéfinir ou d'effacer, ils deviennent des propriétés.
    pub fn poser_nom_longueur(&mut self, f: R) {
        if self.t.l(f, 0) & POSEE != 0 {
            return;
        }
        for cle in [self.rac[rac::A_LENGTH], self.rac[rac::A_NAME]] {
            if let Some(v) = self.speciale(f, cle) {
                self.definir(f, cle, v, CACHEE | LECTURE);
            }
        }
        let h = self.t.l(f, 0);
        self.t.e(f, 0, h | POSEE);
    }
    /// `IsConstructor`.
    pub fn constructeur(&self, f: V) -> bool {
        if self.t.est(f, k::PROXY) {
            return self.constructeur(self.t.l(f, 3));
        }
        if !self.t.est(f, k::FON) {
            return false;
        }
        let c = self.t.l(f, 3);
        if !est_ent(c) {
            return val_ent(self.t.l(c, 5)) as u32 & (F_FLECHE | F_METHODE | F_GEN | F_ASYNC) == 0;
        }
        let id = val_ent(c) as u32;
        if id >= HOTES {
            return true;
        }
        let n = &natif::NATIFS[id as usize];
        match n.genre {
            Genre::Liee => self.constructeur(self.t.l(self.t.l(f, 4), 2)),
            // `Symbol` et `BigInt` se construisent au sens de la norme, puis refusent `new`.
            Genre::Js => n.construit() || matches!(n.nom, "Symbol" | "BigInt"),
            _ => false,
        }
    }
    /// Objet `prototype` d'une fonction, créé au premier besoin.
    pub fn prototype(&mut self, f: R) -> V {
        let p = self.t.l(f, 6);
        if p != 0 {
            return p;
        }
        let dr = val_ent(self.t.l(self.t.l(f, 3), 5)) as u32;
        // Il est fait d'objets du royaume de la fonction, quel que soit celui qui le demande.
        if self.multi && dr >> royaume::DECALAGE != self.courant {
            let avant = self.courant;
            self.vers_royaume(dr >> royaume::DECALAGE);
            let p = self.prototype(f);
            self.vers_royaume(avant);
            return p;
        }
        if dr & F_GEN != 0 {
            let fo = self.forme_racine(self.rac[if dr & F_ASYNC != 0 { rac::P_AGEN } else { rac::P_GEN }], 2);
            let p = self.objet_de(fo);
            self.t.ev(f, 6, p);
            return p;
        }
        let p = self.objet();
        self.definir(p, self.rac[rac::A_CONSTRUCTOR], f, CACHEE);
        self.t.ev(f, 6, p);
        p
    }
    pub fn ecrire(&mut self, o: V, cle: R, v: V) -> Result<(), ()> {
        if self.ecrire_(o, cle, v, o)? == MARQUE {
            self.jouer()?;
        }
        Ok(())
    }
    /// Écriture ; `MARQUE` si `acces` doit être appelé pour la faire.
    pub fn ecrire_(&mut self, o: V, cle: R, v: V, mut recu: V) -> Res {
        self.refus = false;
        if !self.t.est_objet(o) {
            if matches!(o, INDEF | NUL | TROU) {
                let (c, q) = (self.rust_cle(cle), if o == NUL { "null" } else { "undefined" });
                return Err(self.erreur(&format!("TypeError: Cannot set properties of {q} (setting '{c}')")));
            }
            if self.prive(cle) {
                return Err(self.prive_absent());
            }
            return Ok(INDEF);
        }
        let h = self.t.l(o, 0);
        match h as u8 {
            k::TAB => {
                if h & FIGE != 0 {
                    return Err(self.lecture_seule(cle));
                }
                if h & ARGS != 0 && (cle == self.rac[rac::A_LENGTH] || cle == self.rac[rac::S_ITER]) {
                    self.detacher(o);
                }
                if cle == self.rac[rac::A_LENGTH] && self.t.l(o, 5) & LONGUEUR_PROPRE == 0 {
                    if self.t.l(o, 5) & LONGUEUR_FIXE != 0 {
                        return Err(self.lecture_seule(cle));
                    }
                    let x = self.num(v)?;
                    let mut n = x as u32;
                    if n as f64 != x {
                        return Err(self.erreur("RangeError: Invalid array length"));
                    }
                    let voulu = n;
                    if h & PERCE != 0 {
                        n = self.raccourcir(o, n);
                    }
                    for i in n..self.t.l(o, 4).min(if self.t.l(o, 3) == 0 { 0 } else { self.t.l(self.t.l(o, 3), 1) }) {
                        self.t.e(self.t.l(o, 3), 2 + i as usize, TROU);
                    }
                    self.t.e(o, 4, n);
                    if n != voulu {
                        self.refus = true;
                        return Err(self.erreur("TypeError: Cannot delete property of array"));
                    }
                    return Ok(INDEF);
                }
                if let Some(i) = self.indice(cle).filter(|&i| (h & PERCE == 0 || self.case(self.t.l(o, 1), cle).is_none()) && (h & INEXT == 0 || (i < self.t.l(o, 4) && self.el(o, i) != TROU))) {
                    self.au_dela(o, i, cle)?;
                    self.mettre_el_loin(o, i, v)?;
                    return Ok(INDEF);
                }
                if let Some(i) = self.indice(cle) {
                    // Élément à part (accesseur, droits) ou tableau non extensible.
                    if self.case(self.t.l(o, 1), cle).is_none() {
                        self.au_dela(o, i, cle)?;
                    }
                }
            }
            // Les caractères d'un texte emballé ne s'écrivent pas.
            k::OBJ if h & EMBALLE != 0 && self.caractere_emballe(o, cle).is_some() => return Err(self.lecture_seule(cle)),
            k::VUE if self.t.l(o, 6) != vues::DATAVIEW => {
                if let Some(x) = vues::numerique(self, cle) {
                    if recu == o {
                        if vues::immuable(self, o) {
                            return Err(self.lecture_seule(cle));
                        }
                        vues::ecrire_el(self, o, x, v)?;
                        return Ok(INDEF);
                    }
                    if vues::immuable(self, o) {
                        return Err(self.lecture_seule(cle));
                    }
                    if vues::rang(self, o, x).is_none() {
                        return Ok(INDEF);
                    }
                    // L'élément est à la vue : rien n'est à chercher sur ses prototypes.
                    return objets::poser_sur(self, recu, cle, v);
                }
            }
            k::FON if cle == self.rac[rac::A_PROTOTYPE] && self.speciale(o, cle).is_some() => {
                // Celui d'une classe ou d'une fonction de base ne se remplace pas.
                let code = self.t.l(o, 3);
                if self.case(self.t.l(o, 1), cle).is_some_and(|c| c & LECTURE != 0) || (est_ref(code) && val_ent(self.t.l(code, 5)) as u32 & F_CLASSE != 0) {
                    return Err(self.lecture_seule(cle));
                }
                self.t.ev(o, 6, v);
                return Ok(INDEF);
            }
            k::FON if cle == self.rac[rac::A_NAME] || cle == self.rac[rac::A_LENGTH] => self.poser_nom_longueur(o),
            k::PROXY if !self.prive(cle) => {
                let (c, g) = self.proxy(o)?;
                let f = self.lire(g, self.rac[rac::A_SET])?;
                if f == INDEF || f == NUL {
                    return self.ecrire_(c, cle, v, recu);
                }
                let r = self.appeler(f, g, &[c, cle, v, recu])?;
                if !self.vrai(r) {
                    let c = self.rust_cle(cle);
                    self.refus = true;
                    return Err(self.erreur(&format!("TypeError: 'set' on proxy: trap returned falsish for property '{c}'")));
                }
                // Une propriété figée de la cible ne peut pas paraître changée.
                if let Some((w, dr)) = objets::descripteur(self, c, cle)? {
                    if dr & FIXE != 0 && if dr & ACCES != 0 { self.t.l(w, 3) == INDEF } else { dr & LECTURE != 0 && !objets::meme_valeur(self, v, w) } {
                        return Err(self.erreur("TypeError: 'set' on proxy: trap returned truish for a frozen property"));
                    }
                }
                return Ok(INDEF);
            }
            k::OBJ if h & GLOBAL != 0 && self.t.sorte(cle) != k::SYM => {
                let n = self.rust(cle);
                if let Some(&i) = self.index.get(&n) {
                    let g = self.glob_de(o);
                    if self.t.l(g, 2 + i as usize) != TROU {
                        self.t.ev(g, 2 + i as usize, v);
                        return Ok(INDEF);
                    }
                }
            }
            _ => {}
        }
        // Propriété propre, puis ce que les prototypes imposent : accesseur, lecture seule, proxy.
        let mut x = o;
        while est_ref(x) && x != 0 {
            let f = self.t.l(x, 1);
            if self.t.sorte(x) == k::PROXY && x != o {
                return self.ecrire_(x, cle, v, recu);
            }
            // Un tableau typé parmi les prototypes : ses éléments priment, et rien n'est au-delà.
            if x != o && self.t.sorte(x) == k::VUE && self.t.l(x, 6) != vues::DATAVIEW {
                if let Some(n) = vues::numerique(self, cle) {
                    if vues::immuable(self, x) {
                        return Err(self.lecture_seule(cle));
                    }
                    if vues::rang(self, x, n).is_none() {
                        return Ok(INDEF);
                    }
                    break;
                }
            }
            if let Some(c) = self.case(f, cle) {
                if c & ACCES != 0 {
                    let p = self.lire_case(x, self.lignes(f), c & CASE);
                    let s = self.t.l(p, 3);
                    if s == INDEF {
                        let c = self.rust_cle(cle);
                        self.refus = true;
                    return Err(self.erreur(&format!("TypeError: Cannot set property {c} of object which has only a getter")));
                    }
                    self.acces = (s, recu, [v, 0, 0, 0], 1);
                    return Ok(MARQUE);
                }
                if c & LECTURE != 0 {
                    return Err(self.lecture_seule(cle));
                }
                if x == o && recu == o {
                    self.ecrire_case(o, self.lignes(f), c & CASE, v);
                    return Ok(INDEF);
                }
                break;
            }
            x = self.t.l(f, 1);
        }
        if self.manquer(cle) {
            return Err(self.prive_absent());
        }
        // Un proxy receveur dont rien n'intercepte la définition vaut sa cible.
        while self.t.est(recu, k::PROXY) && !self.prive(cle) {
            let (c, g) = self.proxy(recu)?;
            let (a, b) = (self.nom("getOwnPropertyDescriptor"), self.nom("defineProperty"));
            if !matches!(self.trouver(g, a), Trouve::Absent) || !matches!(self.trouver(g, b), Trouve::Absent) {
                return objets::poser_sur(self, recu, cle, v);
            }
            recu = c;
        }
        if self.t.est(recu, k::VUE) && vues::numerique(self, cle).is_some() {
            return objets::poser_sur(self, recu, cle, v);
        }
        // Un receveur autre que l'objet visé : ni primitif, ni accesseur, ni lecture seule.
        if !self.t.est_objet(recu) {
            self.refus = true;
            let c = self.rust_cle(cle);
            return Err(self.erreur(&format!("TypeError: Cannot create property '{c}' on a primitive value")));
        }
        if recu != o && !self.t.est(recu, k::PROXY) {
            if self.case(self.t.l(recu, 1), cle).is_some_and(|c| c & (ACCES | LECTURE) != 0) {
                self.refus = true;
                return Err(self.lecture_seule(cle));
            }
        }
        if self.t.est_objet(recu) {
            if self.t.l(recu, 0) & INEXT != 0 {
                let c = self.rust_cle(cle);
                self.refus = true;
                return Err(self.erreur(&format!("TypeError: Cannot add property {c}, object is not extensible")));
            }
            let f = self.t.l(recu, 1);
            if self.t.est(recu, k::TAB) && self.indice(cle).is_some() && (self.t.l(recu, 0) & PERCE == 0 || self.case(f, cle).is_none()) {
                let i = self.indice(cle).unwrap();
                self.au_dela(recu, i, cle)?;
                self.mettre_el_loin(recu, i, v)?;
            } else if self.case(f, cle).is_some_and(|c| c & ACCES != 0) {
                return self.ecrire_(recu, cle, v, recu);
            } else {
                self.definir(recu, cle, v, 0);
            }
        }
        Ok(INDEF)
    }
    /// Élément éventuellement très éloigné : les places vides ne sont pas allouées au-delà du raisonnable.
    /// Hors du mode strict, une écriture refusée passe inaperçue.
    fn tolerer(&mut self, r: Res) -> Res {
        if r.is_err() && std::mem::take(&mut self.refus) && val_ent(self.t.l(self.cadres.last().unwrap().code, 5)) as u32 & F_LAXE != 0 {
            self.rac[rac::LEVE] = 0;
            return Ok(INDEF);
        }
        r
    }
    /// Tableau dont les éléments sont tous ordinaires.
    #[inline(always)]
    pub fn simple(&self, o: V) -> bool {
        self.t.est(o, k::TAB) && self.t.l(o, 0) & PERCE == 0
    }
    /// Longueur d'un tableau percé ramenée à `n` : un élément non configurable l'arrête juste après lui.
    pub fn raccourcir(&mut self, o: R, mut n: u32) -> u32 {
        let mut l: Vec<(u32, R)> = objets::cles_de_forme(self, o).into_iter().filter_map(|c| self.indice(c).map(|i| (i, c))).filter(|x| x.0 >= n).collect();
        l.sort_unstable_by(|a, b| b.0.cmp(&a.0));
        for (i, c) in l {
            if !self.supprimer(o, c) {
                n = i + 1;
                break;
            }
        }
        n
    }
    fn loin(&self, o: R, i: u32) -> bool {
        let e = self.t.l(o, 3);
        i > (if e == 0 { 0 } else { self.t.l(e, 1) }).saturating_add(1 << 22)
    }
    /// L'élément `i` (de clé `c`) rejoint la forme avec les droits `dr` ; sa case reste vide.
    pub fn percer(&mut self, o: R, i: u32, c: R, v: V, dr: u32) -> Result<(), ()> {
        if self.t.l(o, 0) & INEXT != 0 && self.case(self.t.l(o, 1), c).is_none() {
            return Err(self.lecture_seule(c));
        }
        if self.el(o, i) != TROU {
            self.mettre_el(o, i, TROU);
        }
        if i >= self.t.l(o, 4) {
            self.t.e(o, 4, i + 1);
        }
        let h = self.t.l(o, 0);
        self.t.e(o, 0, h | PERCE);
        self.redefinir(o, c, v, dr);
        Ok(())
    }
    /// Un objet `arguments` : `length` cesse de suivre les éléments.
    pub fn detacher(&mut self, o: R) {
        if self.t.l(o, 5) & LONGUEUR_PROPRE != 0 {
            return;
        }
        let n = self.t.nombre(self.t.l(o, 4) as f64);
        let d = self.t.l(o, 5);
        self.t.e(o, 5, d | LONGUEUR_PROPRE);
        let h = self.t.l(o, 0);
        self.t.e(o, 0, h | PERCE);
        self.redefinir(o, self.rac[rac::A_LENGTH], n, CACHEE);
        self.redefinir(o, self.rac[rac::S_ITER], self.rac[rac::ITER_TAB], CACHEE);
    }
    /// Avant d'écrire l'élément `i` d'un tableau, au-delà peut-être de sa longueur.
    fn au_dela(&mut self, o: R, i: u32, cle: R) -> Result<(), ()> {
        if i >= self.t.l(o, 4) {
            if self.t.l(o, 0) & ARGS != 0 {
                self.detacher(o);
            } else if self.t.l(o, 5) & LONGUEUR_FIXE != 0 {
                return Err(self.lecture_seule(cle));
            }
        }
        Ok(())
    }
    pub fn mettre_el_loin(&mut self, o: R, i: u32, v: V) -> Result<(), ()> {
        if self.loin(o, i) {
            // Très au-delà de ce qui est alloué : une propriété de la forme, et le tableau est percé.
            let c = self.t.texte(&i.to_string());
            let c = self.t.atome(c);
            return self.percer(o, i, c, v, 0);
        }
        self.mettre_el(o, i, v);
        Ok(())
    }
    #[cold]
    fn lecture_seule(&mut self, cle: R) {
        self.refus = true;
        let c = self.rust_cle(cle);
        self.erreur(&format!("TypeError: Cannot assign to read only property '{c}' of object"))
    }
    pub fn lire_el(&mut self, o: V, c: V) -> Res {
        if est_ent(c) && self.t.est(o, k::VUE) && self.t.l(o, 6) != vues::DATAVIEW {
            return Ok(vues::lire_el(self, o, val_ent(c) as f64));
        }
        if est_ent(c) && self.t.est_texte(o) {
            return Ok(self.caractere(o, val_ent(c) as u32));
        }
        if matches!(o, INDEF | NUL) {
            // La clé d'un objet n'est pas convertie : la lecture lève d'abord.
            let s = if self.t.est_objet(c) { "[object]".to_string() } else { self.rust(c) };
            let c = self.nom(&s);
            return self.lire(o, c);
        }
        let c = self.cle(c)?;
        self.lire_(o, c)
    }
    pub fn a_propre(&mut self, o: V, cle: R) -> bool {
        if self.t.est_texte(o) {
            return cle == self.rac[rac::A_LENGTH] || self.indice(cle).is_some_and(|i| i < self.t.l(o, 1));
        }
        if self.t.est_objet(o) && self.t.l(o, 0) & GLOBAL != 0 {
            return self.trouver_propre(o, cle).is_some();
        }
        if self.t.est(o, k::PROXY) {
            return self.a_propre(self.t.l(o, 3), cle);
        }
        self.t.est_objet(o) && ({
            let f = self.t.l(o, 1);
            self.case(f, cle).is_some()
        } || self.speciale(o, cle).is_some())
    }

    // ---- caches ----
    #[inline(never)]
    fn lire_lent(&mut self, o: V, ca: R, c: usize) -> Res {
        let m = 2 + c * CACHE;
        let cle = self.t.l(ca, m);
        let v = self.lire_(o, cle)?;
        // Mémoriser seulement ce qui se retrouve par la forme.
        if self.t.est_objet(o) && self.t.sorte(o) != k::PROXY && self.t.l(o, 0) & GLOBAL == 0 && !(self.t.sorte(o) == k::OBJ && self.t.l(o, 0) & EMBALLE != 0 && self.indice(cle).is_some()) && !(self.t.sorte(o) == k::VUE && vues::numerique(self, cle).is_some()) && !(self.t.sorte(o) != k::OBJ && self.speciale(o, cle).is_some()) {
            let f0 = self.t.l(o, 1);
            let (mut x, mut f) = (o, f0);
            loop {
                if self.t.l(f, 0) & DICO != 0 || self.t.sorte(x) == k::PROXY || self.t.l(x, 0) & GLOBAL != 0 {
                    return Ok(v);
                }
                if let Some(case) = self.case(f, cle) {
                    let (mu, case, l) = (if case & ACCES != 0 { MUTEUR } else { 0 }, case & CASE, self.lignes(f));
                    let mot = mu | if case < l { LIGNE | (3 + case) } else { 2 + case - l };
                    let (mot, p) = if x == o { (mot, 0) } else { (mot | HERITE, x) };
                    self.memoriser(ca, m, f0, mot, p);
                    self.commun[rang_commun(f0, cle)] = [f0, cle, mot, p, self.epoque_proto];
                    return Ok(v);
                }
                x = self.t.l(f, 1);
                if !est_ref(x) || x == 0 {
                    // Absente partout : reste vraie tant qu'aucun prototype ne change.
                    self.memoriser(ca, m, f0, HERITE, INDEF);
                    self.commun[rang_commun(f0, cle)] = [f0, cle, HERITE, INDEF, self.epoque_proto];
                    return Ok(v);
                }
                f = self.t.l(x, 1);
            }
        }
        Ok(v)
    }
    fn memoriser(&mut self, ca: R, m: usize, f: R, mot: u32, p: V) {
        // La plus récente en tête ; l'autre glisse. Les entrées par prototype partagent une époque.
        if self.t.l(ca, m + 7) != ent(self.epoque_proto as i32 & 0x3fff_ffff) {
            for d in [1, 4] {
                if val_ent(self.t.l(ca, m + d + 1)) as u32 & (HERITE | AJOUT) != 0 {
                    self.t.e(ca, m + d, 0);
                }
            }
            self.t.e(ca, m + 7, ent(self.epoque_proto as i32 & 0x3fff_ffff));
        }
        if self.t.l(ca, m + 1) != f {
            (0..3).for_each(|i| self.t.e(ca, m + 4 + i, self.t.l(ca, m + 1 + i)));
        }
        self.t.ev(ca, m + 1, f);
        self.t.e(ca, m + 2, ent(mot as i32));
        self.t.ev(ca, m + 3, p);
    }
    /// `def` : définit une propriété propre sans consulter les prototypes (littéraux, champs de classe).
    #[inline(never)]
    fn ecrire_lent(&mut self, o: V, v: V, ca: R, c: usize, def: bool) -> Res {
        let m = 2 + c * CACHE;
        let cle = self.t.l(ca, m);
        let obj = self.t.est(o, k::OBJ) && self.t.l(o, 0) & (PROTO | GLOBAL) == 0;
        let f0 = if obj { self.t.l(o, 1) } else { 0 };
        if def && self.t.est_objet(o) && !self.t.est(o, k::PROXY) {
            self.peut_definir(o, cle)?;
            self.redefinir(o, cle, v, 0);
        } else if self.ecrire_(o, cle, v, o)? == MARQUE {
            return Ok(MARQUE);
        }
        if f0 == 0 {
            return Ok(INDEF);
        }
        let f = self.t.l(o, 1);
        if self.t.l(f, 0) & DICO != 0 {
            return Ok(INDEF);
        }
        let Some(case) = self.case(f, cle) else { return Ok(INDEF) };
        let (case, l) = (case & CASE, self.lignes(f));
        let mot = if case < l { LIGNE | (3 + case) } else { case - l + 2 };
        if f == f0 {
            self.memoriser(ca, m, f0, mot, 0);
        } else if self.t.l(o, 0) & INEXT == 0 {
            // Un ajout en débordement repasse toujours par ici : la place peut manquer.
            self.memoriser(ca, m, f0, mot | AJOUT, f);
        }
        Ok(INDEF)
    }

    // ---- fonctions ----
    pub fn fonction_native(&mut self, id: u32) -> R {
        self.fonction_liee(id, 0)
    }
    /// Fonction native qui porte une donnée (voir `donnee`).
    pub fn fonction_liee(&mut self, id: u32, donnee: V) -> R {
        let r = self.t.neuf(k::FON, 8);
        for (i, v) in [self.rac[rac::F_FON], 0, ent(id as i32), donnee, INDEF, 0, 0].into_iter().enumerate() {
            self.t.e(r, 1 + i, v);
        }
        r
    }
    /// Installe un script compilé dans le tas ; rend sa fonction.
    pub fn installer(&mut self, p: compile::ProgrammeRef) -> R {
        // Un nom privé (`#x`) devient un symbole propre à ce script et à sa classe.
        let mut prives: FxHashMap<&str, R> = FxHashMap::default();
        let nommer = |m: &mut Vm, s: &'_ str, l: &mut FxHashMap<&str, R>| {
            if !s.starts_with('\0') {
                return m.nom(s);
            }
            if s.starts_with("\0\0") {
                return m.nom(&s[1..]);
            }
            if let Some(&r) = l.get(s) {
                return r;
            }
            0
        };
        for s in p.fonctions.iter().flat_map(|f| &f.consts).filter_map(|c| if let Constante::Texte(s) = c { Some(s) } else { None }).chain(&p.noms) {
            if s.starts_with("\0#") && !prives.contains_key(s.as_str()) {
                let d = self.nom(s[1..].split('@').next().unwrap());
                let y = objets::symbole(self, d, true);
                prives.insert(s, y);
            }
        }
        let noms: Vec<R> = p.noms.iter().map(|n| nommer(self, n, &mut prives)).collect();
        let mut codes: Vec<R> = vec![0; p.fonctions.len()];
        // Les fonctions internes ont un numéro plus grand : installer à rebours.
        for (i, f) in p.fonctions.iter().enumerate().rev() {
            let ins = self.t.brut(&serrer(&f.ins));
            let cs = self.t.vals(f.consts.len() as u32, 0);
            for (j, c) in f.consts.iter().enumerate() {
                let v = match c {
                    Constante::Texte(s) => nommer(self, s, &mut prives),
                    Constante::Texte16(u) => self.t.texte16(u),
                    Constante::Gabarit(l, b) => {
                        let (x, y) = (self.tableau(l.len() as u32), self.tableau(b.len() as u32));
                        for (l, b) in l.iter().zip(b) {
                            let v = l.as_ref().map_or(INDEF, |s| self.t.texte(s));
                            self.pousser(x, v);
                            let v = self.t.texte(b);
                            self.pousser(y, v);
                        }
                        let c = self.nom("raw");
                        self.definir(x, c, y, CACHEE | LECTURE | FIXE);
                        // L'objet du gabarit et ses textes bruts sont gelés.
                        for t in [x, y] {
                            let h = self.t.l(t, 0);
                            self.t.e(t, 0, h | INEXT | FIGE);
                        }
                        x
                    }
                    Constante::Reel(b) => self.t.nombre(f64::from_bits(*b)),
                    Constante::Grand(s) => grand::neuf(self, &grand::analyser(s).unwrap_or_default()).unwrap_or(INDEF),
                    Constante::Fonction(n) => codes[*n],
                };
                self.t.ev(cs, 2 + j, v);
            }
            let ca = self.t.vals(f.caches.len() as u32, 0);
            for (j, n) in f.caches.iter().enumerate() {
                self.t.ev(ca, 2 + j, noms[*n as usize]);
            }
            let nom = self.nom(&f.nom);
            let r = self.t.neuf(k::CODE, 11);
            let regs = f.registres as i32 | (f.params as i32) << 16 | (f.longueur.min(63) as i32) << 24;
            for (j, v) in [ins, cs, ca, ent(regs), ent((f.drapeaux | F_DORT | self.courant << royaume::DECALAGE) as i32), nom, 0, ent(4), ent(f.source.0 as i32), ent(f.source.1 as i32)].into_iter().enumerate() {
                self.t.e(r, 1 + j, v);
            }
            codes[i] = r;
        }
        self.fermeture(codes[0], 0, INDEF, 0)
    }
    /// Premier appel d'une fonction : ses instructions reprennent leur forme exécutable et ses caches
    /// leur taille. Rien ne se ramasse ici (seulement aux points sûrs) : les références restent bonnes.
    #[cold]
    #[inline(never)]
    fn eveiller(&mut self, code: R) {
        let ins = desserrer(&self.t.octets(self.t.l(code, 1)));
        // SAFETY : des mots de 64 bits vus comme des octets (machine petit-boutiste).
        let o = unsafe { std::slice::from_raw_parts(ins.as_ptr().cast::<u8>(), ins.len() * 8) };
        // Aligné sur 8 octets : l'en-tête d'un BRUT en fait 8.
        let ins = self.t.brut(o);
        self.t.ev(code, 1, ins);
        let noms = self.t.l(code, 3);
        let n = self.t.l(noms, 1) as usize;
        let ca = self.t.vals((n * CACHE) as u32, 0);
        for j in 0..n {
            self.t.ev(ca, 2 + j * CACHE, self.t.l(noms, 2 + j));
            self.t.e(ca, 2 + j * CACHE + 2, ent(0));
            self.t.e(ca, 2 + j * CACHE + 5, ent(0));
            self.t.e(ca, 2 + j * CACHE + 7, ent(0));
        }
        self.t.ev(code, 3, ca);
        let dr = val_ent(self.t.l(code, 5)) as u32;
        self.t.e(code, 5, ent((dr & !F_DORT) as i32));
    }
    #[inline(always)]
    fn fermeture(&mut self, code: R, ctx: V, ceci: V, origine: V) -> R {
        let forme = match val_ent(self.t.l(code, 5)) as u32 & (F_GEN | F_ASYNC) {
            0 => rac::F_FON,
            F_GEN => rac::F_GENFN,
            F_ASYNC => rac::F_ASFN,
            _ => rac::F_AGFN,
        };
        let r = self.t.neuf(k::FON, 8);
        self.t.e(r, 1, self.rac[forme]);
        self.t.e(r, 2, 0);
        self.t.e(r, 3, code);
        self.t.e(r, 4, ctx);
        self.t.e(r, 5, ceci);
        self.t.e(r, 6, 0);
        self.t.e(r, 7, origine);
        r
    }
    /// Réserve les positions d'un nouveau texte.
    pub(crate) fn placer(&mut self, src: &str) -> u32 {
        let d = self.sources;
        self.sources += src.len() as u32;
        if self.garder_textes {
            self.textes.push((d, Texte { clair: std::cell::OnceCell::from(Box::from(src)), serre: Box::default() }));
        }
        d
    }
    /// Texte compris entre deux positions, s'il a été gardé.
    pub fn texte_source(&self, debut: u32, fin: u32) -> Option<&str> {
        let i = self.textes.partition_point(|t| t.0 <= debut).checked_sub(1)?;
        let (d, t) = &self.textes[i];
        t.lire().get((debut - d) as usize..(fin - d) as usize)
    }
    /// Au repos : la source des scripts ne sert plus qu'à `toString`, elle attend comprimée.
    pub fn serrer_textes(&mut self) {
        self.textes.iter_mut().for_each(|t| t.1.serrer());
    }
    /// Exécute un texte pendant qu'une fonction native tourne (`eval`, `Function`).
    pub fn evaluer(&mut self, src: &str) -> Res {
        let g = self.rac[rac::GLOBJ];
        self.evaluer_avec(src, g)
    }
    /// Comme `evaluer`, avec le `this` du code évalué (celui de l'appelant pour un eval direct).
    pub(crate) fn evaluer_avec(&mut self, src: &str, ceci: V) -> Res {
        self.evaluer_dans(src, ceci, Default::default(), 0)
    }
    /// Comme `evaluer_avec`, sous le contexte `ctx` où vivent les variables que nomme `e`.
    pub(crate) fn compiler(&mut self, src: &str) -> Res {
        self.compiler_eval(src, &Default::default())
    }
    fn compiler_eval(&mut self, src: &str, e: &compile::Evalue) -> Res {
        let d = self.placer(src);
        let p = compile::compiler_pour(src, self, d, Some(e)).map_err(|e| self.erreur(&if e.contains("SyntaxError") { e } else { format!("SyntaxError: {e}") }))?;
        self.verifier_declarations(&p.declare)?;
        Ok(self.installer(&p))
    }
    /// `CanDeclareGlobalFunction` et `CanDeclareGlobalVar` : avant que l'eval ne déclare quoi que ce soit.
    fn verifier_declarations(&mut self, noms: &[(String, bool)]) -> Result<(), ()> {
        let g = self.rac[rac::GLOBJ];
        for (nom, fonction) in noms {
            let cle = self.nom(nom);
            let ferme = self.t.l(g, 0) & INEXT != 0;
            let refus = match self.case(self.t.l(g, 1), cle) {
                Some(c) => *fonction && c & FIXE != 0 && c & (LECTURE | CACHEE | ACCES) != 0,
                None => ferme && !self.index.get(nom).is_some_and(|&i| self.t.l(self.rac[rac::GLOB], 2 + i as usize) != TROU),
            };
            if refus {
                return Err(self.erreur(&format!("TypeError: Cannot declare global {nom}")));
            }
        }
        Ok(())
    }
    pub(crate) fn evaluer_dans(&mut self, src: &str, ceci: V, e: compile::Evalue, ctx: V) -> Res {
        let f = self.compiler_eval(src, &e)?;
        self.t.ev(f, 4, ctx);
        if let Some(c) = self.cadres.last().filter(|_| e.contexte.fonction) {
            // `super` et `new.target` sont ceux de l'appelant.
            let (maison, nt) = (self.t.l(c.fon, 7), c.nt);
            self.t.ev(f, 7, maison);
            self.cible_eval = if nt == 0 { INDEF } else { nt };
        }
        self.appeler(f, ceci, &[])
    }
    fn est_eval(&self, f: V) -> bool {
        if !self.t.est(f, k::FON) {
            return false;
        }
        let code = self.t.l(f, 3);
        est_ent(code) && (val_ent(code) as u32) < HOTES && natif::NATIFS[val_ent(code) as usize].nom == "eval"
    }
    /// Fonction dont `caller` et `arguments` lèvent : tout sauf une fonction ordinaire non stricte.
    pub(crate) fn restreinte(&self, f: V) -> bool {
        if !self.t.est(f, k::FON) {
            return true;
        }
        let code = self.t.l(f, 3);
        if est_ent(code) {
            return false;
        }
        let dr = val_ent(self.t.l(code, 5)) as u32;
        dr & F_LAXE == 0 || dr & (F_FLECHE | F_METHODE | F_GEN | F_ASYNC | F_CLASSE) != 0
    }
    /// L'appelant du natif en cours est-il du code strict ?
    pub(crate) fn appelant_strict(&self) -> bool {
        self.cadres.last().is_some_and(|c| val_ent(self.t.l(c.code, 5)) as u32 & F_LAXE == 0)
    }
    /// Variables que voit l'eval direct en cours, et le contexte de son appelant.
    pub(crate) fn portee_eval(&mut self) -> (compile::Evalue, V) {
        let mut e = compile::Evalue::default();
        let Some(c) = self.cadres.last().copied() else { return (e, 0) };
        // L'instruction d'appel est la précédente ; la liste, celle d'avant.
        if c.pc >= 2 {
            let i = unsafe { *(self.t.base.add(self.t.l(c.code, 1) as usize + 8) as *const u64).add(c.pc as usize - 2) };
            if i as u16 == Op::PorteeEval as u16 {
                let k = self.t.l(self.t.l(c.code, 2), 2 + (i >> 32) as usize);
                for x in self.rust(k).split('\u{2}') {
                    if let Some(f) = x.strip_prefix('\u{3}') {
                        let f: u16 = f.parse().unwrap_or(0);
                        let cx = &mut e.contexte;
                        (cx.fonction, cx.methode, cx.champ, cx.derive) = (f & 1 != 0, f & 2 != 0, f & 4 != 0, f & 8 != 0);
                        cx.locale = f & 16 != 0;
                        continue;
                    }
                    if let Some(a) = x.strip_prefix('\u{5}') {
                        let mut a = a.split('\u{1}').map(|n| n.parse::<u16>().unwrap_or(0));
                        if let (Some(n), Some(i), Some(var)) = (a.next(), a.next(), a.next()) {
                            e.avecs.push((n, i, var != 0));
                        }
                        continue;
                    }
                    if let Some(a) = x.strip_prefix('\u{6}') {
                        let mut a = a.splitn(3, '\u{1}');
                        if let (Some(d), Some(p), Some(nom)) = (a.next(), a.next(), a.next()) {
                            e.infos.push((nom.into(), d.parse().unwrap_or(0), p == "1"));
                        }
                        continue;
                    }
                    if let Some(nom) = x.strip_prefix('\u{7}') {
                        e.lexicales.push(nom.into());
                        continue;
                    }
                    let mut x = x.splitn(3, '\u{1}');
                    let (Some(n), Some(i), Some(nom)) = (x.next(), x.next(), x.next()) else { continue };
                    e.externes.push((nom.into(), n.parse().unwrap_or(0), i.parse().unwrap_or(0)));
                }
            }
        }
        (e, c.ctx)
    }
    pub fn executer(&mut self, src: &str) -> Result<V, String> {
        let d = self.placer(src);
        let f = self.depot.as_ref().filter(|x| src.len() >= x.seuil).map(|x| x.chemin(src));
        let lu = f.as_ref().and_then(|f| std::fs::read(f).ok()).and_then(|b| depot::decoder(&b, self, d));
        let p = match lu {
            Some(p) => p,
            None => {
                let p = compile::compiler(src, self, d)?;
                if let Some((f, b)) = f.and_then(|f| Some((f, depot::encoder(&p, &self.noms, d)?))) {
                    self.depot.as_mut().unwrap().a_ecrire.push((f, b));
                }
                p
            }
        };
        self.non_geres.extend(p.non_geres.iter().cloned());
        let f = self.installer(&p);
        self.pw(0, f);
        // Au premier niveau, même en mode strict, `this` est l'objet global.
        self.pw(1, self.rac[rac::GLOBJ]);
        self.lancer(0, 0)
    }
    /// Appelle une fonction globale sans argument.
    pub fn appeler_global(&mut self, nom: &str) -> Result<V, String> {
        let f = self.lire_global(nom);
        self.pw(0, f);
        self.pw(1, INDEF);
        self.lancer(0, 0)
    }
    fn lancer(&mut self, bas: u32, argc: u32) -> Result<V, String> {
        self.lancer_v(bas, argc).map_err(|e| self.decrire(e))
    }
    /// Appel depuis le programme hôte, aucune fonction JavaScript n'étant en cours. L'erreur est la valeur levée.
    pub fn lancer_v(&mut self, bas: u32, argc: u32) -> Result<V, V> {
        let fond = self.cadres.len();
        let ne = self.essais.len();
        self.boucle(bas, argc).map_err(|()| {
            self.cadres.truncate(fond);
            self.essais.truncate(ne);
            std::mem::replace(&mut self.rac[rac::LEVE], 0)
        })
    }
    /// Message d'une valeur levée, avec la pile d'appels si c'est une erreur.
    pub fn decrire(&mut self, e: V) -> String {
        if self.t.est_objet(e) {
            if let Ok(s) = self.lire(e, self.rac[rac::A_STACK]) {
                if self.t.est_texte(s) {
                    return self.rust(s);
                }
            }
        }
        self.rust(e)
    }
    /// Appelle `f` au sommet, ramassage permis ; `f` et les arguments ne doivent plus servir ensuite.
    pub fn appeler_sommet(&mut self, f: V, ceci: V, args: &[V]) -> Result<V, V> {
        let bas = self.cadres.last().map_or(0, |c| c.haut).max(self.bas_libre);
        self.pw(bas, f);
        self.pw(bas + 1, ceci);
        args.iter().enumerate().for_each(|(i, &v)| self.pw(bas + 2 + i as u32, v));
        self.lancer_v(bas, args.len() as u32)
    }
    #[inline(always)]
    pub fn pl(&self, i: u32) -> V {
        // SAFETY : indices bornés par le contrôle de profondeur à l'appel.
        unsafe { *self.pile.add(i as usize) }
    }
    #[inline(always)]
    pub fn pw(&mut self, i: u32, v: V) {
        unsafe { *self.pile.add(i as usize) = v }
    }

    /// Prépare l'appel de pile[bas] ; `Ok(Some(v))` : fonction native, déjà terminée.
    /// `Ok(None)` : un cadre a été empilé. `nt` : `new.target`, 0 pour un appel simple.
    #[inline(always)]
    fn entrer(&mut self, bas: u32, argc: u32, dst: u16, nt: V) -> Result<Option<V>, ()> {
        let f = self.pl(bas);
        if !self.t.est(f, k::FON) {
            return self.entrer_autre(bas, argc, dst, nt);
        }
        let code = self.t.l(f, 3);
        if est_ent(code) {
            return self.natif(bas, argc, dst, val_ent(code) as u32, nt);
        }
        let rp = val_ent(self.t.l(code, 4)) as u32;
        let (regs, params) = (rp & 0xffff, rp >> 16 & 0xff);
        let dr = val_ent(self.t.l(code, 5)) as u32;
        if dr & F_DORT != 0 {
            self.eveiller(code);
        }
        let base = bas + 1;
        if nt | dr & (F_FLECHE | F_LAXE | F_CLASSE) != 0 {
            self.preparer_ceci(f, code, base, dr, nt)?;
        }
        let fin = base + regs.max(argc + 1);
        if fin as usize > PILE || self.cadres.len() > 20000 {
            return Err(self.erreur("RangeError: Maximum call stack size exceeded"));
        }
        // Registres vides, sauf les arguments reçus ; ceux en trop ne restent que si `arguments` ou `...reste` les lit.
        let de = if argc > params && dr & (F_ARGUMENTS | F_RESTE) == 0 { params } else { argc };
        // SAFETY : `fin` vient d'être borné par la taille de la pile, et `base + de < fin`.
        unsafe { std::slice::from_raw_parts_mut(self.pile.add((base + de + 1) as usize), (fin - base - de - 1) as usize) }.fill(INDEF);
        let haut = self.cadres.last().map_or(0, |c| c.haut).max(fin);
        let ctx = self.t.l(f, 4);
        self.cadres.push(Cadre { code, fon: f, ctx, pc: 0, base, haut, argc, dst, nt, gen: 0, genre: Genre::Js });
        Ok(None)
    }
    #[inline(always)]
    fn preparer_ceci(&mut self, f: R, code: R, base: u32, dr: u32, nt: V) -> Result<(), ()> {
        if nt != 0 {
            if dr & (F_FLECHE | F_METHODE | F_GEN | F_ASYNC) != 0 {
                let s = self.rust(self.t.l(code, 6));
                return Err(self.erreur(&format!("TypeError: {s} is not a constructor")));
            }
            let o = if dr & F_DERIVE != 0 {
                TROU
            } else if nt == f {
                self.instance(f, code)
            } else {
                let mut p = self.lire(nt, self.rac[rac::A_PROTOTYPE])?;
                if !self.t.est_objet(p) {
                    // `GetPrototypeFromConstructor` : le prototype de base du royaume de `new.target`.
                    p = self.rac[rac::P_OBJ];
                    if self.multi {
                        let r = self.royaume_de(nt);
                        p = self.pendant(p, r).unwrap_or(p);
                    }
                }
                let n = if self.t.est(nt, k::FON) && !est_ent(self.t.l(nt, 3)) { val_ent(self.t.l(self.t.l(nt, 3), 8)) as u32 } else { 4 };
                let f = self.forme_racine(p, n);
                self.objet_de(f)
            };
            self.pw(base, o);
        } else if dr & F_FLECHE != 0 {
            let c = self.t.l(f, 5);
            self.pw(base, c);
        } else if dr & F_CLASSE != 0 {
            // L'erreur est celle du royaume de la classe.
            if self.multi {
                self.vers_royaume(dr >> royaume::DECALAGE);
            }
            let s = self.rust(self.t.l(code, 6));
            return Err(self.erreur(&format!("TypeError: Class constructor {s} cannot be invoked without 'new'")));
        } else if matches!(self.pl(base), INDEF | NUL) {
            self.pw(base, self.rac[rac::GLOBJ]);
        } else if !self.t.est_objet(self.pl(base)) {
            let o = objets::emballer(self, self.pl(base));
            self.pw(base, o);
        }
        Ok(())
    }
    /// Proxy appelé, ou valeur qui n'est pas une fonction.
    #[cold]
    fn entrer_autre(&mut self, bas: u32, argc: u32, dst: u16, nt: V) -> Result<Option<V>, ()> {
        let f = self.pl(bas);
        if !self.appelable(f) {
            return Err(self.pas_fonction(f));
        }
        let (c, g) = self.proxy(f)?;
        let t = self.lire_nom(g, if nt != 0 { "construct" } else { "apply" })?;
        if t == INDEF || t == NUL {
            self.pw(bas, c);
            return self.entrer(bas, argc, dst, if nt == f { c } else { nt });
        }
        let l = self.tableau(argc);
        (0..argc).for_each(|i| self.pousser(l, self.pl(bas + 2 + i)));
        let ceci = self.pl(bas + 1);
        let a = if nt != 0 { [c, l, nt] } else { [c, ceci, l] };
        if nt != 0 {
            let r = self.appeler(t, g, &a)?;
            if !self.t.est_objet(r) {
                return Err(self.erreur("TypeError: 'construct' on proxy: trap returned a non-object"));
            }
            return Ok(Some(r));
        }
        self.pw(bas, t);
        self.pw(bas + 1, g);
        a.iter().enumerate().for_each(|(i, &v)| self.pw(bas + 2 + i as u32, v));
        self.entrer_(bas, 3, dst)
    }
    #[cold]
    fn pas_fonction(&mut self, f: V) {
        let s = if self.t.est_objet(f) { "object".into() } else if self.t.est(f, k::SYM) { "symbol".into() } else { self.rust(f) };
        self.erreur(&format!("TypeError: {s} is not a function"))
    }
    /// Objet neuf pour `new f`, avec autant de cases en ligne que les précédents en ont eu besoin.
    #[inline(always)]
    fn instance(&mut self, f: R, code: R) -> R {
        let mut fo = self.t.l(code, 7);
        let p = self.t.l(f, 6);
        if fo == 0 || p == 0 || self.t.l(fo, 1) != p {
            let p = self.prototype(f);
            let p = if self.t.est_objet(p) { p } else { self.racines_de(val_ent(self.t.l(code, 5)) as u32 >> royaume::DECALAGE)[rac::P_OBJ] };
            fo = self.forme_racine(p, val_ent(self.t.l(code, 8)) as u32);
            self.t.ev(code, 7, fo);
        }
        self.objet_de(fo)
    }
    /// Fonctions natives : résultat immédiat, ou cadre d'itération pour celles qui rappellent du JavaScript.
    #[inline(never)]
    fn natif(&mut self, bas: u32, argc: u32, dst: u16, id: u32, nt: V) -> Result<Option<V>, ()> {
        if self.multi {
            // Une fonction native travaille dans le royaume où elle a été créée.
            let (avant, r) = (self.courant, self.royaume_de(self.pl(bas)));
            self.vers_royaume(r);
            let x = self.natif_(bas, argc, dst, id, nt);
            self.vers_royaume(avant);
            return x;
        }
        self.natif_(bas, argc, dst, id, nt)
    }
    fn natif_(&mut self, bas: u32, argc: u32, dst: u16, id: u32, nt: V) -> Result<Option<V>, ()> {
        if id >= HOTES {
            let h = self.hote.clone().unwrap();
            return h.appel(self, id - HOTES, bas + 1, argc).map(Some);
        }
        let n = &natif::NATIFS[id as usize];
        if nt != 0 && n.genre == Genre::Js && !n.construit() {
            return Err(self.erreur(&format!("TypeError: {} is not a constructor", n.nom)));
        }
        if n.sur == natif::PT && !self.ordinaire(n.nom, bas, argc) {
            // Méthode de tableau sur autre chose : version écrite en JavaScript.
            let f = self.generique(n.nom)?;
            self.pw(bas, f);
            return self.entrer_(bas, argc, dst);
        }
        match n.genre {
            Genre::Js => {
                // `super(x)` vers Object : toujours un objet neuf, `x` est ignoré.
                let argc = if nt != 0 && nt != self.pl(bas) && n.nom == "Object" { 0 } else { argc };
                // `Map` et `Set` étendus : le prototype est posé avant le remplissage, qui doit voir les
                // méthodes `set` et `add` de la sous-classe.
                if nt != 0 && nt != self.pl(bas) && matches!(n.nom, "Map" | "Set") {
                    let ensemble = n.nom == "Set";
                    let x = if argc > 0 { self.pl(bas + 2) } else { INDEF };
                    let v = (n.f)(self, bas + 1, 0, true)?;
                    let p = self.lire(nt, self.rac[rac::A_PROTOTYPE])?;
                    if self.t.est_objet(p) {
                        self.changer_proto(v, p);
                    } else if self.multi {
                        let (r, defaut) = (self.royaume_de(nt), self.proto_de(v));
                        let p = self.pendant_proto(defaut, r);
                        if p != defaut {
                            self.changer_proto(v, p);
                        }
                    }
                    self.pw(bas, x);
                    natif::remplir_collection(self, bas + 1, v, x, ensemble)?;
                    return Ok(Some(v));
                }
                let v = (n.f)(self, bas + 1, argc, nt != 0)?;
                if nt != 0 && nt != self.pl(bas) && self.t.est_objet(v) {
                    // Classe qui étend un objet de base.
                    let p = self.lire(nt, self.rac[rac::A_PROTOTYPE])?;
                    if self.t.est_objet(p) {
                        self.changer_proto(v, p);
                    } else if self.multi {
                        let (r, defaut) = (self.royaume_de(nt), self.proto_de(v));
                        let p = self.pendant_proto(defaut, r);
                        if p != defaut {
                            self.changer_proto(v, p);
                        }
                    }
                }
                Ok(Some(v))
            }
            Genre::Appel => {
                // f.call(ceci, …) : tout glisse d'un cran.
                for i in 0..argc.max(1) + 1 {
                    let v = if i < argc + 1 { self.pl(bas + 1 + i) } else { INDEF };
                    self.pw(bas + i, v);
                }
                self.entrer_(bas, argc.saturating_sub(1), dst)
            }
            Genre::Applique | Genre::ReflectAppel => {
                let d = (n.genre == Genre::ReflectAppel) as u32;
                let f = self.pl(bas + 1 + d);
                let (c, a) = (if argc > d { self.pl(bas + 2 + d) } else { INDEF }, if argc > 1 + d { self.pl(bas + 3 + d) } else { INDEF });
                if d == 1 && !self.t.est_objet(a) {
                    return Err(self.erreur("TypeError: Reflect.apply : the argument list is not an object"));
                }
                self.pw(bas, f);
                self.pw(bas + 1, c);
                let m = self.deverser(bas + 2, a)?;
                self.entrer_(bas, m, dst)
            }
            Genre::Construire => {
                let f = self.pl(bas + 2);
                let (a, nt) = (if argc > 1 { self.pl(bas + 3) } else { INDEF }, if argc > 2 { self.pl(bas + 4) } else { f });
                if !self.constructeur(f) || !self.constructeur(nt) {
                    return Err(self.erreur("TypeError: Reflect.construct : not a constructor"));
                }
                if !self.t.est_objet(a) {
                    return Err(self.erreur("TypeError: Reflect.construct : the argument list is not an object"));
                }
                self.pw(bas, f);
                self.pw(bas + 1, INDEF);
                let m = self.deverser(bas + 2, a)?;
                self.entrer(bas, m, dst, nt)
            }
            Genre::Liee => {
                let d = self.t.l(self.pl(bas), 4);
                let k = self.t.l(d, 1) - 2;
                if (bas + argc + k) as usize + 8 > PILE {
                    return Err(self.erreur("RangeError: Maximum call stack size exceeded"));
                }
                (0..argc).rev().for_each(|i| self.pw(bas + 2 + k + i, self.pl(bas + 2 + i)));
                (0..k).for_each(|i| self.pw(bas + 2 + i, self.t.l(d, 4 + i as usize)));
                let (moi, f) = (self.pl(bas), self.t.l(d, 2));
                self.pw(bas, f);
                self.pw(bas + 1, self.t.l(d, 3));
                self.entrer(bas, argc + k, dst, if nt == moi { f } else { nt })
            }
            Genre::Suivant | Genre::Leve | Genre::Retour => {
                let o = self.pl(bas + 1);
                let c = if self.t.est(o, k::OBJ) { self.propre(o, self.rac[rac::S_INTERNE]).unwrap_or(0) } else { 0 };
                if !self.t.est(c, k::VALS) {
                    return Err(self.erreur("TypeError: next method called on incompatible receiver"));
                }
                let v = if argc > 0 { self.pl(bas + 2) } else { INDEF };
                self.reprendre(bas, c, [Genre::Suivant, Genre::Leve, Genre::Retour].iter().position(|g| *g == n.genre).unwrap() as i32, v, dst)
            }
            Genre::Reprise => {
                // Fonction asynchrone : (état, mode, valeur).
                let (c, g, v) = (self.pl(bas + 2), val_ent(self.pl(bas + 3)), self.pl(bas + 4));
                self.reprendre(bas, c, g, v, dst)
            }
            g => {
                // Fenêtre : [this][rappel][this du rappel][résultat][rang] puis celle de l'appel.
                let base = bas + 1;
                (argc..12).for_each(|i| self.pw(base + 1 + i, INDEF));
                let g = natif::commencer(self, g, base, argc)?;
                let haut = self.cadres.last().map_or(0, |c| c.haut).max(base + 13);
                self.cadres.push(Cadre { code: 0, fon: 0, ctx: 0, pc: 0, base, haut, argc, dst, nt: 0, gen: 0, genre: g });
                match self.avancer(None)? {
                    Some(v) => {
                        self.cadres.pop();
                        Ok(Some(v))
                    }
                    None => Ok(None),
                }
            }
        }
    }
    /// Tableau `arguments`, ou `...reste` à partir du rang `de`, rangé ensuite dans le registre `a`.
    #[inline(never)]
    fn arguments(&mut self, a: usize, de: u32, reste: bool, nomme: bool) -> V {
        let h = *self.cadres.last().unwrap();
        let regs = val_ent(self.t.l(h.code, 4)) as u32;
        let np = regs >> 16 & 0xff;
        let de = if reste { de } else { 0 };
        let l = self.tableau(h.argc.saturating_sub(de));
        for j in de..h.argc {
            self.pousser(l, self.pl(h.base + 1 + j));
        }
        // Les arguments en trop occupaient les registres des variables. Avec les deux
        // instructions, `Arguments` passe la première : elle les laisse à `Reste`.
        let dr = val_ent(self.t.l(h.code, 5)) as u32;
        if reste || dr & F_RESTE == 0 {
            for j in np..h.argc {
                if j as usize + 1 != a {
                    self.pw(h.base + 1 + j, INDEF);
                }
            }
        }
        if !reste {
            let h = self.t.l(l, 0);
            self.t.e(l, 0, h | ARGS);
            self.t.e(l, 1, self.rac[rac::F_ARGS]);
            // `callee` : posé seulement si le programme le nomme.
            if nomme {
                let k = self.nom("callee");
                if dr & F_LAXE != 0 {
                    let f = self.cadres.last().unwrap().fon;
                    self.definir(l, k, f, CACHEE);
                } else {
                    let h = self.t.l(l, 0);
                    self.t.e(l, 0, h | PERCE);
                    let t = self.rac[rac::LANCEUR];
                    objets::def_accesseur(self, l, k, (t, t), CACHEE | FIXE);
                }
            }
        }
        l
    }
    /// Prépare l'appel décrit par `acces`, au-dessus du cadre courant (compteur déjà rangé).
    #[inline(never)]
    fn jouer_acces(&mut self, dst: u16) -> Result<Option<V>, ()> {
        let (f, c, a, n) = self.acces;
        let bas = self.cadres.last().unwrap().haut;
        self.pw(bas, f);
        self.pw(bas + 1, c);
        (0..n).for_each(|j| self.pw(bas + 2 + j, a[j as usize]));
        self.entrer_(bas, n, dst)
    }
    #[inline(never)]
    fn entrer_(&mut self, bas: u32, argc: u32, dst: u16) -> Result<Option<V>, ()> {
        self.entrer(bas, argc, dst, 0)
    }
    /// Méthode de tableau écrite en JavaScript, pour un `this` qui n'est pas un tableau.
    /// La méthode native convient : un tableau ordinaire, et pour celles qui créent un tableau, aucune
    /// espèce (`constructor[Symbol.species]`) à consulter.
    fn ordinaire(&mut self, nom: &str, bas: u32, argc: u32) -> bool {
        let c = self.pl(bas + 1);
        // Un indice hérité transparaît par les trous : ces tableaux-là passent à la version générique.
        if !self.t.est(c, k::TAB) || self.t.l(c, 0) & ARGS != 0 && nom != "slice" || !self.simple(c) || self.indices_herites && (matches!(nom, "forEach" | "every" | "some" | "map" | "filter" | "reduce" | "reduceRight" | "find" | "findIndex") || (0..self.t.l(c, 4)).any(|i| self.el(c, i) == TROU)) {
            return false;
        }
        // Un point de départ à convertir peut appeler du JavaScript : c'est l'affaire de la version générique.
        if matches!(nom, "indexOf" | "lastIndexOf" | "includes") && argc > 1 && !est_ent(self.pl(bas + 3)) {
            return false;
        }
        // Gelé ou non extensible : la version générique lève les erreurs qu'il faut.
        if self.t.l(c, 0) & (FIGE | INEXT) != 0 && matches!(nom, "push" | "pop" | "shift" | "unshift" | "splice" | "sort" | "reverse" | "fill") {
            return false;
        }
        // `length` non modifiable : l'écrire doit lever.
        if self.t.l(c, 5) & LONGUEUR_FIXE != 0 && matches!(nom, "push" | "pop" | "shift" | "unshift" | "splice") {
            return false;
        }
        if !matches!(nom, "concat" | "filter" | "map" | "slice" | "splice") {
            return true;
        }
        let cle = self.rac[rac::A_CONSTRUCTOR];
        if self.t.l(self.t.l(c, 1), 1) != self.rac[rac::P_TAB] || self.case(self.t.l(c, 1), cle).is_some() {
            return false;
        }
        // `concat` étale aussi les objets qui le demandent (`Symbol.isConcatSpreadable`).
        nom != "concat" || (0..argc).all(|i| {
            let v = self.pl(bas + 2 + i);
            !self.t.est_objet(v) || (self.simple(v) && self.t.l(v, 0) & ARGS == 0 && self.nombre(self.t.l(v, 1)) == 0)
        })
    }
    pub fn generique(&mut self, nom: &str) -> Res {
        let g = self.rac[rac::GENERIQUES];
        self.lire_nom(g, nom)
    }
    /// Étale un tableau (ou ce qui y ressemble) dans la pile.
    fn deverser(&mut self, bas: u32, a: V) -> Result<u32, ()> {
        if matches!(a, INDEF | NUL) {
            return Ok(0);
        }
        let a = objets::en_tableau(self, a)?;
        let m = self.t.l(a, 4);
        if (bas + m) as usize + 8 > PILE {
            return Err(self.erreur("RangeError: Maximum call stack size exceeded"));
        }
        for i in 0..m {
            let v = self.el(a, i);
            self.pw(bas + i, if v == TROU { INDEF } else { v });
        }
        Ok(m)
    }

    // ---- fonctions suspendues ----
    /// Range le cadre du dessus dans sa cellule d'état ; il reste empilé. `recu` : registre de la valeur de reprise.
    fn suspendre(&mut self, c: R, recu: u16) {
        let h = *self.cadres.last().unwrap();
        let n = val_ent(self.t.l(h.code, 4)) as u32 & 0xffff;
        let v = self.t.vals(n, INDEF);
        (0..n).for_each(|i| self.t.e(v, 2 + i as usize, self.pl(h.base + i)));
        let prof = self.cadres.len() as u32;
        let de = self.essais.iter().position(|e| e.cadre >= prof).unwrap_or(self.essais.len());
        let l = self.essais.split_off(de);
        let e = self.t.vals(l.len() as u32 * 2, 0);
        for (i, x) in l.iter().enumerate() {
            self.t.e(e, 2 + 2 * i, ent(x.pc as i32));
            self.t.e(e, 3 + 2 * i, x.ctx);
        }
        for (i, v) in [(gen::ETAT, ent(1)), (gen::FON, h.fon), (gen::CTX, h.ctx), (gen::PC, ent(h.pc as i32)), (gen::ARGC, ent(h.argc as i32)), (gen::REGS, v), (gen::ESSAIS, e), (gen::RECU, ent(recu as i32))] {
            self.t.ev(c, i, v);
        }
    }
    pub fn resultat(&mut self, v: V, fini: bool) -> R {
        let o = self.objet_de(self.rac[rac::F_ITERRES]);
        self.t.e(o, 3, v);
        self.t.e(o, 4, bool_v(fini));
        o
    }
    /// Remet en place une fonction suspendue. `mode` : 0 valeur, 1 exception, 2 retour forcé.
    fn reprendre(&mut self, bas: u32, c: R, mode: i32, v: V, dst: u16) -> Result<Option<V>, ()> {
        let etat = val_ent(self.t.l(c, gen::ETAT));
        if etat == 3 {
            return Err(self.erreur("TypeError: Generator is already running"));
        }
        if etat == 2 || (etat == 0 && mode != 0) {
            self.t.e(c, gen::ETAT, ent(2));
            return match mode {
                0 => Ok(Some(self.resultat(INDEF, true))),
                1 => {
                    self.rac[rac::LEVE] = v;
                    Err(())
                }
                _ => Ok(Some(self.resultat(v, true))),
            };
        }
        let (f, regs) = (self.t.l(c, gen::FON), self.t.l(c, gen::REGS));
        let (code, n, base) = (self.t.l(f, 3), self.t.l(regs, 1), bas + 1);
        if (base + n) as usize > PILE || self.cadres.len() > 20000 {
            return Err(self.erreur("RangeError: Maximum call stack size exceeded"));
        }
        (0..n).for_each(|i| self.pw(base + i, self.t.l(regs, 2 + i as usize)));
        let haut = self.cadres.last().map_or(0, |c| c.haut).max(base + n);
        self.cadres.push(Cadre { code, fon: f, ctx: self.t.l(c, gen::CTX), pc: val_ent(self.t.l(c, gen::PC)) as u32, base, haut, argc: val_ent(self.t.l(c, gen::ARGC)) as u32, dst, nt: 0, gen: c, genre: Genre::Js });
        let e = self.t.l(c, gen::ESSAIS);
        for i in 0..self.t.l(e, 1) as usize / 2 {
            self.essais.push(Essai { cadre: self.cadres.len() as u32, pc: val_ent(self.t.l(e, 2 + 2 * i)) as u32, ctx: self.t.l(e, 3 + 2 * i) });
        }
        self.t.e(c, gen::ETAT, ent(3));
        self.t.e(c, gen::REGS, 0);
        match mode {
            0 => {
                let r = val_ent(self.t.l(c, gen::RECU)) as u32;
                if r != 0xffff {
                    self.pw(base + r, v);
                }
                Ok(None)
            }
            1 => {
                self.rac[rac::LEVE] = v;
                Err(())
            }
            _ => {
                self.rac[rac::LEVE] = self.rac[rac::SENT];
                self.rac[rac::SENT_V] = v;
                Err(())
            }
        }
    }
    /// Fait avancer le cadre d'itération du dessus jusqu'au prochain cadre JavaScript (`None`) ou à la fin.
    fn avancer(&mut self, mut rendu: Option<V>) -> Result<Option<V>, ()> {
        loop {
            let c = *self.cadres.last().unwrap();
            match natif::suite(self, c.genre, c.base, rendu)? {
                Some(v) => return Ok(Some(v)),
                None => match self.entrer_(c.base + 7, natif::rappel_args(c.genre), 0)? {
                    Some(v) => rendu = Some(v),
                    None => return Ok(None),
                },
            }
        }
    }

    /// Exécute pile[bas] jusqu'à son retour.
    pub fn boucle(&mut self, bas: u32, argc: u32) -> Res {
        self.boucle_(bas, argc, 0)
    }
    fn boucle_(&mut self, bas: u32, argc: u32, nt: V) -> Res {
        // Une boucle imbriquée ne doit pas déranger le chemin rapide de celle qui l'appelle.
        let fond = self.fond;
        let r = self.derouler(bas, argc, nt);
        self.fond = fond;
        r
    }
    // Le chemin rapide relit l'état du cadre à chaque tour : certaines mises à jour ne servent que sans lui.
    #[allow(unused_assignments)]
    fn derouler(&mut self, bas: u32, argc: u32, nt: V) -> Res {
        let fond = self.cadres.len();
        match self.entrer(bas, argc, 0, nt) {
            Ok(Some(v)) => return Ok(v),
            Ok(None) => {}
            Err(()) => {
                // Exception injectée dans une fonction suspendue : elle peut l'attraper.
                let Some(e) = self.essais.pop_if(|e| e.cadre as usize > fond) else { return Err(()) };
                self.cadres.truncate(e.cadre as usize);
                let c = self.cadres.last_mut().unwrap();
                c.pc = e.pc;
                c.ctx = e.ctx;
            }
        }
        let b = self.t.base;
        // État du cadre courant, gardé en variables locales ; relu après tout ramassage.
        let mut r: *mut u32;
        let mut pc: *const u64;
        let mut ctx: V;
        let mut cs: R;
        let mut ca: R;
        let mut debut: *const u64;
        macro_rules! charger {
            () => {{
                if self.multi {
                    let code = self.cadres.last().unwrap().code;
                    self.vers_royaume(val_ent(self.t.l(code, 5)) as u32 >> royaume::DECALAGE);
                }
                let c = self.cadres.last().unwrap();
                // SAFETY : cadre JavaScript ; ses références viennent d'être mises à jour.
                unsafe {
                    r = self.pile.add(c.base as usize);
                    debut = b.add(self.t.l(c.code, 1) as usize + 8) as *const u64;
                    pc = debut.add(c.pc as usize);
                }
                ctx = c.ctx;
                cs = self.t.l(c.code, 2);
                ca = self.t.l(c.code, 3);
            }};
        }
        macro_rules! ranger {
            () => {{
                let c = self.cadres.last_mut().unwrap();
                c.pc = unsafe { pc.offset_from(debut) } as u32;
                c.ctx = ctx;
            }};
        }
        charger!();
        // SAFETY (toute la boucle) : les instructions viennent du compilateur ; registres, constantes et caches
        // qu'elles nomment existent. Les références viennent du tas, dont tout décalage reste dans la réserve.
        'exec: loop {
            let i: u64;
            // Opérandes extraits dans chaque branche : les extraire ici les ferait garder en mémoire.
            macro_rules! decoder {
                ($a:ident, $b:ident, $c:ident) => {
                    #[allow(unused_variables)]
                    let ($a, $b, $c) = ((i >> 16) as u16 as usize, (i >> 32) as u16 as usize, (i >> 48) as usize);
                };
            }
            macro_rules! g {
                ($x:expr) => {
                    unsafe { *r.add($x) }
                };
            }
            macro_rules! s {
                ($x:expr, $v:expr) => {{
                    let v = $v;
                    unsafe { *r.add($x) = v }
                }};
            }
            macro_rules! saut {
                ($d:expr) => {{
                    let d = $d as isize;
                    pc = unsafe { pc.offset(d) };
                    // Point sûr : fin de tour de boucle.
                    if d < 0 {
                        if self.t.haut > self.t.limite {
                            ranger!();
                            self.ramasser(false);
                            charger!();
                        }
                        self.carburant -= 1;
                        if self.carburant == 0 {
                            ou!(self.controler_duree());
                        }
                    }
                }};
            }
            macro_rules! leve {
                () => {{
                    let Some(e) = self.essais.pop_if(|e| e.cadre as usize > fond) else { return Err(()) };
                    self.cadres.truncate(e.cadre as usize);
                    let c = self.cadres.last_mut().unwrap();
                    c.pc = e.pc;
                    c.ctx = e.ctx;
                    charger!();
                    continue 'exec;
                }};
            }
            macro_rules! ou {
                ($e:expr) => {
                    match $e {
                        Ok(v) => v,
                        Err(()) => leve!(),
                    }
                };
            }
            // Deux entiers : opération directe ; sinon chemin lent.
            macro_rules! arith {
                ($f:ident, $op:tt) => {{
                    decoder!(a, bb, c);
                    let (x, y) = (g!(bb), g!(c));
                    if x & y & 1 != 0 {
                        let z = (val_ent(x) as i64) $op (val_ent(y) as i64);
                        if tient(z) { s!(a, ent(z as i32)); continue; }
                    }
                    match (self.reel_de(x), self.reel_de(y)) {
                        (Some(x), Some(y)) => s!(a, self.t.nombre(x $op y)),
                        _ => s!(a, ou!(grand::operer(self, Op::$f, x, y))),
                    }
                }};
            }
            macro_rules! bits {
                ($f:ident, $op:tt) => {{
                    decoder!(a, bb, c);
                    let (x, y) = (g!(bb), g!(c));
                    if x & y & 1 != 0 {
                        s!(a, ent(val_ent(x) $op val_ent(y)));
                    } else {
                        match (self.reel_de(x), self.reel_de(y)) {
                            (Some(x), Some(y)) => s!(a, self.t.nombre((Self::i32_de(x) $op Self::i32_de(y)) as f64)),
                            _ => s!(a, ou!(grand::operer(self, Op::$f, x, y))),
                        }
                    }
                }};
            }
            macro_rules! compare {
                ($x:expr, $y:expr, $op:tt, $m:pat) => {{
                    let (x, y) = ($x, $y);
                    if x & y & 1 != 0 { (x as i32) $op (y as i32) } else { matches!(ou!(self.comparer(x, y)), Some($m)) }
                }};
            }
            macro_rules! rendre {
                ($v:expr) => {{
                    let mut v = $v;
                    let c = self.cadres.pop().unwrap();
                    if c.nt != 0 {
                        let o = unsafe { *r };
                        if !self.t.est_objet(v) {
                            if v != INDEF && val_ent(self.t.l(c.code, 5)) as u32 & F_DERIVE != 0 {
                                self.erreur("TypeError: Derived constructors may only return object or undefined");
                                while self.essais.last().is_some_and(|e| e.cadre as usize > self.cadres.len()) { self.essais.pop(); }
                                leve!();
                            }
                            if o == TROU {
                                self.erreur("ReferenceError: Must call super constructor in derived class before accessing 'this' or returning from derived constructor");
                                while self.essais.last().is_some_and(|e| e.cadre as usize > self.cadres.len()) { self.essais.pop(); }
                                leve!();
                            }
                            v = o
                        }
                        // Retenir combien de cases il fallait.
                        let n = if est_ref(o) { self.nombre(self.t.l(o, 1)).min(48) } else { 0 };
                        if self.t.est(o, k::OBJ) && n > val_ent(self.t.l(c.code, 8)) as u32 {
                            self.t.e(c.code, 8, ent(n as i32));
                            self.t.e(c.code, 7, 0);
                        }
                    }
                    while self.essais.last().is_some_and(|e| e.cadre as usize > self.cadres.len()) { self.essais.pop(); }
                    let mut dst = c.dst;
                    loop {
                        if self.cadres.len() == fond { return Ok(v); }
                        let h = *self.cadres.last().unwrap();
                        if h.genre == Genre::Js { break; }
                        match self.avancer(Some(v)) {
                            Ok(Some(x)) => { v = x; dst = h.dst; self.cadres.pop(); }
                            Ok(None) => { dst = u16::MAX; break; }
                            Err(()) => { leve!() }
                        }
                    }
                    charger!();
                    if dst != u16::MAX { s!(dst as usize, v); }
                }};
            }
            // Joue `acces` dans un cadre à part, sans empiler d'appel Rust.
            macro_rules! jouer {
                ($dst:expr) => {{
                    ranger!();
                    match self.jouer_acces($dst) {
                        Ok(None) => charger!(),
                        Ok(Some(v)) => {
                            charger!();
                            if $dst != u16::MAX { s!($dst as usize, v); }
                        }
                        Err(()) => leve!(),
                    }
                    continue 'exec;
                }};
            }
            // Les instructions courantes d'abord ; celle qui rend la main se joue ci-dessous, en entier.
            // Le chemin rapide enchaîne les appels sans changer de royaume : il s'efface s'il y en a plusieurs.
            #[cfg(not(feature = "compter"))]
            if !self.multi {
                let suite = rapide::lancer(self, pc, r, ca, ctx, fond);
                if suite == rapide::LEVE {
                    leve!();
                }
                if suite == rapide::FINI {
                    return Ok(self.sortie.1);
                }
                charger!();
                (pc, ctx) = self.sortie;
            }
            i = unsafe { *pc };
            pc = unsafe { pc.add(1) };
            #[cfg(feature = "compter")]
            {
                self.ops[i as u16 as usize] += 1;
                self.paires[self.op_avant * 256 + i as u16 as usize] += 1;
                self.op_avant = i as u16 as usize;
                self.chrono();
            }
            // SAFETY : `op` a été écrit par `ins` à partir d'un `Op`.
            match unsafe { std::mem::transmute::<u16, Op>(i as u16) } {
                Op::Const => {
                    decoder!(a, bb, c);
                    s!(a, self.t.l(cs, 2 + (i >> 32) as usize))
                }
                Op::Imm => {
                    decoder!(a, bb, c);
                    s!(a, (i >> 32) as u32)
                }
                Op::Copie => {
                    decoder!(a, bb, c);
                    s!(a, g!(bb))
                }
                Op::Copie2 => {
                    decoder!(a, bb, c);
                    s!(a, g!(bb));
                    s!(a + 1, g!(c));
                }
                Op::Aiguille | Op::PorteeEval => {}
                Op::LitObj => {
                    decoder!(a, bb, c);
                    let (de, n) = plage(bb);
                    let m = 2 + c * CACHE;
                    // La première entrée de cache garde la forme de l'objet fini.
                    let o = self.objet_de(self.rac[rac::FORMES + n]);
                    for j in 0..n {
                        self.redefinir(o, self.t.l(ca, m + j * CACHE), g!(de + j), 0);
                    }
                    let f = self.t.l(o, 1);
                    if self.t.l(f, 0) & (DICO | SPECIALE) == 0 && self.lignes(f) as usize == n && self.nombre(f) as usize == n {
                        self.t.ev(ca, m + 1, f);
                    }
                    s!(a, o);
                }
                Op::LitTab => {
                    decoder!(a, bb, c);
                    let (de, n) = plage(bb);
                    let l = self.tableau(n as u32);
                    for j in 0..n {
                        self.pousser(l, g!(de + j));
                    }
                    s!(a, l);
                }
                Op::LireGlobal => {
                    decoder!(a, bb, c);
                    let n = (i >> 32) as usize;
                    let v = self.t.l(self.rac[rac::GLOB], 2 + n);
                    if v == TROU {
                        let v = ou!(self.global_absent(n));
                        if v == MARQUE { jouer!(a as u16) }
                        s!(a, v);
                        continue;
                    }
                    s!(a, v);
                }
                Op::EcrireGlobal => {
                    decoder!(a, bb, c);
                    let v = g!(a);
                    let n = (i >> 32) as usize;
                    if self.t.l(self.rac[rac::GLOB], 2 + n) == TROU && self.nombre(self.t.l(self.rac[rac::GLOBJ], 1)) > 0 {
                        // Peut-être un accesseur de `globalThis`.
                        let c = self.noms[n].clone();
                        let c = self.nom(&c);
                        let g = self.rac[rac::GLOBJ];
                        let r = self.ecrire_(g, c, v, g);
                        if ou!(self.tolerer(r)) == MARQUE { jouer!(u16::MAX) }
                        continue;
                    }
                    self.t.ev(self.rac[rac::GLOB], 2 + n, v);
                }
                op @ (Op::LireCtx | Op::LireCtxV) => {
                    decoder!(a, bb, c);
                    let mut x = ctx;
                    for _ in 0..bb {
                        x = self.t.l(x, 1);
                    }
                    let v = self.t.l(x, 2 + c);
                    if op == Op::LireCtxV && v == TROU {
                        self.erreur("ReferenceError: Cannot access variable before initialization");
                        leve!();
                    }
                    s!(a, v);
                }
                Op::EcrireCtx => {
                    decoder!(a, bb, c);
                    let mut x = ctx;
                    for _ in 0..bb {
                        x = self.t.l(x, 1);
                    }
                    self.t.ev(x, 2 + c, g!(a));
                }
                Op::LireImport => {
                    decoder!(a, bb, c);
                    let t = g!(bb);
                    let x = self.t.l(t, 2 + 2 * c);
                    let v = self.t.l(x, 2 + val_ent(self.t.l(t, 3 + 2 * c)) as usize);
                    if v == TROU {
                        self.erreur("ReferenceError: Cannot access variable before initialization");
                        leve!();
                    }
                    s!(a, v);
                }
                Op::Importateur => {
                    decoder!(a, bb, c);
                    if self.rac[rac::IMPORTATEUR] == 0 {
                        self.rac[rac::IMPORTATEUR] = self.fonction_native(natif::numero("modImporter"));
                    }
                    s!(a, self.rac[rac::IMPORTATEUR]);
                }
                Op::OuvrirCtx => {
                    decoder!(a, bb, c);
                    let n = (i >> 32) as usize;
                    let x = self.t.neuf(k::CTX, 2 + n);
                    self.t.e(x, 1, ctx);
                    (0..n).for_each(|j| self.t.e(x, 2 + j, INDEF));
                    ctx = x;
                }
                Op::FermerCtx => {
                    decoder!(a, bb, c);
                    for _ in 0..a {
                        ctx = self.t.l(ctx, 1);
                    }
                }
                Op::CopierCtx => {
                    decoder!(a, bb, c);
                    let n = (self.t.l(ctx, 0) >> 16) as usize * 2;
                    let x = self.t.neuf(k::CTX, n);
                    (1..n).for_each(|j| self.t.e(x, j, self.t.l(ctx, j)));
                    ctx = x;
                }
                Op::NeufObj => {
                    decoder!(a, bb, c);
                    s!(a, self.objet_de(self.rac[rac::FORMES + bb]))
                }
                Op::NeufTab => {
                    decoder!(a, bb, c);
                    s!(a, self.tableau((i >> 32) as u32))
                }
                Op::Pousser => {
                    decoder!(a, bb, c);
                    self.pousser(g!(a), g!(bb))
                }
                Op::EtalerTab => {
                    decoder!(a, bb, c);
                    let (o, x) = (g!(a), g!(bb));
                    ou!(natif::etaler(self, o, x));
                }
                Op::EtalerObj => {
                    decoder!(a, bb, c);
                    let (o, x) = (g!(a), g!(bb));
                    if self.t.est(x, k::OBJ) {
                        let f = self.t.l(x, 1);
                        // `{...x, …}` : l'objet vient de naître, une copie directe de `x` peut le remplacer.
                        if self.nombre(self.t.l(o, 1)) == 0 && self.t.l(f, 0) & (DICO | SPECIALE) == 0 && self.t.l(x, 0) & GLOBAL == 0 && self.t.l(f, 1) == self.rac[rac::P_OBJ] && { let l = self.cles(f); self.t.l(l, 1) == self.nombre(f) } {
                            let n = 3 + self.lignes(f) as usize;
                            let y = self.t.neuf(k::OBJ, n);
                            (1..n).for_each(|j| self.t.e(y, j, self.t.l(x, j)));
                            let d = self.t.l(x, 2);
                            if d != 0 {
                                let m = self.t.l(d, 1);
                                let e = self.t.vals(m, INDEF);
                                (0..m as usize).for_each(|j| self.t.e(e, 2 + j, self.t.l(d, 2 + j)));
                                self.t.e(y, 2, e);
                            }
                            s!(a, y);
                            continue;
                        }
                    }
                    ou!(natif::copier_props(self, o, x));
                }
                Op::Lire => {
                    decoder!(a, bb, c);
                    let o = g!(bb);
                    if est_ref(o) && self.t.l(o, 0) as u8 <= k::PROXY {
                        let f = self.t.l(o, 1);
                        let m = 2 + c * CACHE;
                        let mut d = 1;
                        if self.t.l(ca, m + 1) != f {
                            d = 4;
                        }
                        if d == 1 || self.t.l(ca, m + 4) == f {
                            let w = self.t.l(ca, m + d + 1) >> 1;
                            if w & (LIGNE | HERITE | MUTEUR) == LIGNE {
                                s!(a, self.t.l(o, (w & CASE) as usize));
                                continue;
                            }
                            if w & (HERITE | MUTEUR) == 0 {
                                s!(a, self.t.l(self.t.l(o, 2), (w & CASE) as usize));
                                continue;
                            }
                            if self.t.l(ca, m + 7) >> 1 == self.epoque_proto & 0x3fff_ffff {
                                let p = self.t.l(ca, m + d + 2);
                                // Accesseur porté par l'objet lui-même.
                                let p = if w & HERITE == 0 { o } else { p };
                                let v = if p == INDEF { INDEF } else if w & LIGNE != 0 { self.t.l(p, (w & CASE) as usize) } else { self.t.l(self.t.l(p, 2), (w & CASE) as usize) };
                                if w & MUTEUR != 0 {
                                    let f = self.t.l(v, 2);
                                    if f != INDEF {
                                        self.acces = (f, o, [0; 4], 0);
                                        jouer!(a as u16)
                                    }
                                }
                                s!(a, if w & MUTEUR != 0 { INDEF } else { v });
                                continue;
                            }
                        }
                    }
                    let v = ou!(self.lire_lent(o, ca, c));
                    if v == MARQUE { jouer!(a as u16) }
                    s!(a, v);
                }
                op @ (Op::Ecrire | Op::Definir) => {
                    decoder!(a, bb, c);
                    let (o, v) = (g!(a), g!(bb));
                    if est_ref(o) && self.t.l(o, 0) as u8 == k::OBJ {
                        let f = self.t.l(o, 1);
                        let m = 2 + c * CACHE;
                        let mut d = 1;
                        if self.t.l(ca, m + 1) != f {
                            d = 4;
                        }
                        if d == 1 || self.t.l(ca, m + 4) == f {
                            let w = self.t.l(ca, m + d + 1) >> 1;
                            if w & (LIGNE | AJOUT) == LIGNE {
                                self.t.ev(o, (w & CASE) as usize, v);
                                continue;
                            }
                            if w & LIGNE != 0 {
                                if self.t.l(o, 0) & (PROTO | INEXT) == 0 && self.t.l(ca, m + 7) >> 1 == self.epoque_proto & 0x3fff_ffff {
                                    self.t.ev(o, 1, self.t.l(ca, m + d + 2));
                                    self.t.ev(o, (w & CASE) as usize, v);
                                    continue;
                                }
                            } else if w & AJOUT == 0 {
                                self.t.ev(self.t.l(o, 2), (w & CASE) as usize, v);
                                continue;
                            }
                        }
                    }
                    let r = self.ecrire_lent(o, v, ca, c, op == Op::Definir);
                    if ou!(self.tolerer(r)) == MARQUE { jouer!(u16::MAX) }
                }
                Op::Longueur => {
                    decoder!(a, bb, c);
                    let o = g!(bb);
                    if est_ref(o) {
                        match self.t.sorte(o) {
                            k::TAB if self.t.l(o, 5) & LONGUEUR_PROPRE == 0 => {
                                s!(a, self.t.nombre(self.t.l(o, 4) as f64));
                                continue;
                            }
                            k::T8 | k::T16 | k::CORDE => {
                                s!(a, ent(self.t.l(o, 1) as i32));
                                continue;
                            }
                            _ => {}
                        }
                    }
                    s!(a, ou!(self.lire(o, self.rac[rac::A_LENGTH])));
                }
                Op::LireEl => {
                    decoder!(a, bb, c);
                    let (o, x) = (g!(bb), g!(c));
                    if est_ent(x) && self.t.est(o, k::TAB) {
                        let v = self.el(o, val_ent(x) as u32);
                        if v != TROU {
                            s!(a, v);
                            continue;
                        }
                    } else if est_ref(x) && self.t.l(x, 0) & ATOME != 0 && self.t.est(o, k::OBJ) {
                        let f = self.t.l(o, 1);
                        if let Some(p) = self.case(f, x).filter(|p| p & ACCES == 0) {
                            s!(a, self.lire_case(o, self.lignes(f), p & CASE));
                            continue;
                        }
                    }
                    let v = ou!(self.lire_el(o, x));
                    if v == MARQUE { jouer!(a as u16) }
                    s!(a, v);
                }
                op @ (Op::EcrireEl | Op::DefinirEl) => {
                    decoder!(a, bb, c);
                    let (o, x, v) = (g!(a), g!(bb), g!(c));
                    if est_ent(x) && val_ent(x) >= 0 && est_ref(o) && self.t.l(o, 0) & (0xff | FIGE | PERCE | ARGS) == k::TAB as u32 {
                        ou!(self.mettre_el_loin(o, val_ent(x) as u32, v));
                    } else {
                        if matches!(o, INDEF | NUL) {
                            ou!(self.ecrire_(o, self.rac[rac::A_VALUE], v, o));
                        }
                        let x = ou!(self.cle(x));
                        if op == Op::DefinirEl {
                            ou!(self.peut_definir(o, x));
                            self.redefinir(o, x, v, 0);
                        } else {
                            let r = self.ecrire_(o, x, v, o);
                            if ou!(self.tolerer(r)) == MARQUE { jouer!(u16::MAX) }
                        }
                    }
                }
                Op::SupprimerEl => {
                    decoder!(a, bb, c);
                    let (o, x) = (g!(bb), g!(c));
                    let x = ou!(self.cle(x));
                    if self.simple(o) && self.t.l(o, 0) & (FIGE | INEXT) == 0 && self.indice(x).is_some() {
                        let i = self.indice(x).unwrap();
                        if self.el(o, i) != TROU {
                            self.t.e(self.t.l(o, 3), 2 + i as usize, TROU);
                        }
                    } else if !ou!(objets::effacer(self, o, x)) {
                        if val_ent(self.t.l(self.cadres.last().unwrap().code, 5)) as u32 & F_LAXE != 0 {
                            s!(a, FAUX);
                            continue;
                        }
                        let c = self.rust_cle(x);
                        self.erreur(&format!("TypeError: Cannot delete property '{c}' of object"));
                        leve!();
                    }
                    s!(a, VRAI);
                }
                Op::CleDe => {
                    decoder!(a, bb, c);
                    let (x, o) = (g!(bb), g!(c));
                    let x = if self.t.est_objet(x) && !matches!(o, INDEF | NUL) { ou!(self.cle(x)) } else { x };
                    s!(a, x);
                }
                Op::VerifIterateur => {
                    decoder!(a, bb, c);
                    if !self.t.est_objet(g!(a)) {
                        self.erreur("TypeError: Iterator result is not an object");
                        leve!();
                    }
                }
                Op::DelegueRetour => {
                    decoder!(a, bb, c);
                    if g!(bb) == self.rac[rac::SENT] {
                        self.rac[rac::SENT_V] = g!(a);
                        self.rac[rac::LEVE] = g!(bb);
                        leve!();
                    }
                }
                Op::NouveauPrive => {
                    decoder!(a, bb, c);
                    let d = self.t.l(cs, 2 + (i >> 32) as usize);
                    s!(a, objets::symbole(self, d, true));
                }
                Op::Marque => {
                    decoder!(a, bb, c);
                    let (o, k) = (g!(a), g!(bb));
                    if !self.t.est_objet(o) || self.t.est(o, k::PROXY) || self.propre(o, k).is_none() {
                        self.prive_absent();
                        leve!();
                    }
                }
                Op::Marquer => {
                    decoder!(a, bb, c);
                    let (o, k) = (g!(a), g!(bb));
                    if self.t.est_objet(o) && !self.t.est(o, k::PROXY) {
                        if self.t.l(o, 0) & INEXT != 0 && self.propre(o, k).is_none() {
                            self.erreur("TypeError: Cannot define a private member on a non-extensible object");
                            leve!();
                        }
                        if self.propre(o, k).is_some() {
                            self.erreur("TypeError: Cannot initialize private members twice on the same object");
                            leve!();
                        }
                        if c == 0 {
                            self.definir(o, k, INDEF, CACHEE | LECTURE);
                        }
                    }
                }
                Op::DansAvec => {
                    decoder!(a, bb, c);
                    let (x, o) = (g!(bb), g!(c));
                    let x = ou!(self.cle(x));
                    let mut la = ou!(objets::dans(self, o, x));
                    // `Symbol.unscopables` peut cacher un nom au `with`.
                    if la {
                        let u = ou!(self.lire(o, self.rac[rac::S_UNSCOPABLES]));
                        if self.t.est_objet(u) {
                            let v = ou!(self.lire(u, x));
                            la = !self.vrai(v);
                        }
                    }
                    s!(a, bool_v(la));
                }
                Op::Dans => {
                    decoder!(a, bb, c);
                    let (x, o) = (g!(bb), g!(c));
                    let x = ou!(self.cle(x));
                    if !self.t.est_objet(o) {
                        self.erreur("TypeError: Cannot use 'in' operator on a primitive");
                        leve!();
                    }
                    s!(a, bool_v(ou!(objets::dans(self, o, x))));
                }
                Op::InstanceDe => {
                    decoder!(a, bb, c);
                    let (o, f) = (g!(bb), g!(c));
                    s!(a, bool_v(ou!(objets::instance_de(self, o, f))));
                }
                Op::AppelTerminal => {
                    decoder!(a, bb, c);
                    let argc = (c & 0x3fff) as u32;
                    if c & 0x8000 != 0 {
                        s!(bb + 1, INDEF);
                    }
                    let mut eval = false;
                    if c & 0x4000 != 0 {
                        eval = self.est_eval(g!(bb));
                        self.eval_direct = eval;
                        let ceci = if eval { g!(0) } else { INDEF };
                        s!(bb + 1, ceci);
                    }
                    ranger!();
                    if self.t.haut > self.t.limite {
                        self.ramasser(false);
                    }
                    let ici = self.cadres.last().unwrap().base + bb as u32;
                    let repris = if eval { None } else { self.reprendre_cadre(ici, argc) };
                    let (bas, dst) = repris.unwrap_or((ici, a as u16));
                    match self.entrer(bas, argc, dst, 0) {
                        Ok(None) => charger!(),
                        Ok(Some(v)) => {
                            charger!();
                            s!(a, v);
                        }
                        Err(()) => leve!(),
                    }
                }
                op @ (Op::Appel | Op::AppelNu | Op::Construire | Op::EvalDirect) => {
                    decoder!(a, bb, c);
                    if op == Op::AppelNu {
                        s!(bb + 1, INDEF);
                    } else if op == Op::EvalDirect {
                        // Le drapeau n'est levé que pour l'eval d'origine, qui le consomme aussitôt.
                        self.eval_direct = self.est_eval(g!(bb));
                        let ceci = if self.eval_direct { g!(0) } else { INDEF };
                        s!(bb + 1, ceci);
                    }
                    ranger!();
                    if self.t.haut > self.t.limite {
                        self.ramasser(false);
                    }
                    let bas = self.cadres.last().unwrap().base + bb as u32;
                    let nt = if op == Op::Construire { self.pl(bas) } else { 0 };
                    match self.entrer(bas, c as u32, a as u16, nt) {
                        Ok(None) => charger!(),
                        Ok(Some(v)) => {
                            // Le ramassage éventuel a déplacé instructions et caches.
                            charger!();
                            s!(a, v);
                        }
                        Err(()) => leve!(),
                    }
                }
                Op::Rendre => {
                    decoder!(a, bb, c);
                    rendre!(g!(a))
                }
                Op::RendreIndef => {
                    decoder!(a, bb, c);
                    rendre!(INDEF)
                }
                Op::Add => {
                    decoder!(a, bb, c);
                    let (x, y) = (g!(bb), g!(c));
                    if x & y & 1 != 0 {
                        let z = val_ent(x) as i64 + val_ent(y) as i64;
                        if tient(z) {
                            s!(a, ent(z as i32));
                            continue;
                        }
                    }
                    s!(a, ou!(self.ajouter(x, y)));
                }
                Op::AddI => {
                    decoder!(a, bb, c);
                    let x = g!(bb);
                    let n = c as u16 as i16 as i64;
                    if est_ent(x) {
                        let z = val_ent(x) as i64 + n;
                        if tient(z) {
                            s!(a, ent(z as i32));
                            continue;
                        }
                    }
                    let x = ou!(self.num(x));
                    s!(a, self.t.nombre(x + n as f64));
                }
                Op::Inc => {
                    decoder!(a, bb, c);
                    s!(a, ou!(grand::unaire(self, Op::Inc, g!(bb), c as u16 as i16 as i32)));
                }
                Op::Numerique => {
                    decoder!(a, bb, c);
                    let x = g!(bb);
                    if self.reel_de(x).is_some() {
                        s!(a, x);
                    } else {
                        let v = match ou!(grand::numerique(self, x)) {
                            grand::Num::F(x) => self.t.nombre(x),
                            grand::Num::B(x) => ou!(grand::neuf(self, &x)),
                        };
                        s!(a, v);
                    }
                }
                Op::Sous => {
                    decoder!(a, bb, c);
                    arith!(Sous, -)
                }
                Op::Mult => {
                    decoder!(a, bb, c);
                    let (x, y) = (g!(bb), g!(c));
                    if x & y & 1 != 0 {
                        let z = val_ent(x) as i64 * val_ent(y) as i64;
                        // 0 peut être -0.
                        if z != 0 && tient(z) {
                            s!(a, ent(z as i32));
                            continue;
                        }
                    }
                    match (self.reel_de(x), self.reel_de(y)) {
                        (Some(x), Some(y)) => s!(a, self.t.nombre(x * y)),
                        _ => s!(a, ou!(grand::operer(self, Op::Mult, x, y))),
                    }
                }
                Op::Div => {
                    decoder!(a, bb, c);
                    let (x, y) = (g!(bb), g!(c));
                    match (self.reel_de(x), self.reel_de(y)) {
                        (Some(x), Some(y)) => s!(a, self.t.nombre(x / y)),
                        _ => s!(a, ou!(grand::operer(self, Op::Div, x, y))),
                    }
                }
                Op::Mod => {
                    decoder!(a, bb, c);
                    let (x, y) = (g!(bb), g!(c));
                    if x & y & 1 != 0 && val_ent(x) >= 0 && val_ent(y) > 0 {
                        s!(a, ent(val_ent(x) % val_ent(y)));
                        continue;
                    }
                    match (self.reel_de(x), self.reel_de(y)) {
                        (Some(x), Some(y)) => s!(a, self.t.nombre(x % y)),
                        _ => s!(a, ou!(grand::operer(self, Op::Mod, x, y))),
                    }
                }
                Op::Puis => {
                    decoder!(a, bb, c);
                    let (x, y) = (g!(bb), g!(c));
                    s!(a, ou!(grand::operer(self, Op::Puis, x, y)));
                }
                Op::Et => {
                    decoder!(a, bb, c);
                    bits!(Et, &)
                }
                Op::EtK => {
                    decoder!(a, bb, c);
                    let (x, y) = (g!(bb), c as u16 as i16 as i32);
                    if est_ent(x) {
                        s!(a, ent(val_ent(x) & y));
                    } else {
                        s!(a, ou!(grand::operer(self, Op::Et, x, ent(y))));
                    }
                }
                Op::Ou => {
                    decoder!(a, bb, c);
                    bits!(Ou, |)
                }
                Op::Oux => {
                    decoder!(a, bb, c);
                    bits!(Oux, ^)
                }
                op @ (Op::Gauche | Op::Droite | Op::DroiteNS) => {
                    decoder!(a, bb, c);
                    let (x, y) = (g!(bb), g!(c));
                    s!(a, ou!(grand::operer(self, op, x, y)));
                }
                Op::Lt => {
                    decoder!(a, bb, c);
                    s!(a, bool_v(compare!(g!(bb), g!(c), <, std::cmp::Ordering::Less)))
                }
                Op::Le => {
                    decoder!(a, bb, c);
                    s!(a, bool_v(compare!(g!(bb), g!(c), <=, std::cmp::Ordering::Less | std::cmp::Ordering::Equal)))
                }
                Op::Gt => {
                    decoder!(a, bb, c);
                    s!(a, bool_v(compare!(g!(bb), g!(c), >, std::cmp::Ordering::Greater)))
                }
                Op::Ge => {
                    decoder!(a, bb, c);
                    s!(a, bool_v(compare!(g!(bb), g!(c), >=, std::cmp::Ordering::Greater | std::cmp::Ordering::Equal)))
                }
                Op::Eg => {
                    decoder!(a, bb, c);
                    s!(a, bool_v(ou!(self.laxiste(g!(bb), g!(c)))))
                }
                Op::Ne => {
                    decoder!(a, bb, c);
                    s!(a, bool_v(!ou!(self.laxiste(g!(bb), g!(c)))))
                }
                Op::Seg => {
                    decoder!(a, bb, c);
                    s!(a, bool_v(self.strict(g!(bb), g!(c))))
                }
                Op::Sne => {
                    decoder!(a, bb, c);
                    s!(a, bool_v(!self.strict(g!(bb), g!(c))))
                }
                Op::Non => {
                    decoder!(a, bb, c);
                    s!(a, bool_v(!self.vrai(g!(bb))))
                }
                Op::Neg => {
                    decoder!(a, bb, c);
                    let x = g!(bb);
                    match self.reel_de(x) {
                        Some(x) => s!(a, self.t.nombre(-x)),
                        None => s!(a, ou!(grand::unaire(self, Op::Neg, x, 0))),
                    }
                }
                Op::Num => {
                    decoder!(a, bb, c);
                    let x = g!(bb);
                    if est_ent(x) {
                        s!(a, x);
                    } else {
                        let x = ou!(self.num(x));
                        s!(a, self.t.nombre(x));
                    }
                }
                Op::NonBits => {
                    decoder!(a, bb, c);
                    s!(a, ou!(grand::unaire(self, Op::NonBits, g!(bb), 0)));
                }
                Op::TypeDe => {
                    decoder!(a, bb, c);
                    s!(a, self.rac[rac::TYPES + self.type_de(g!(bb))])
                }
                Op::TypeDeGlobal => {
                    decoder!(a, bb, c);
                    let n = (i >> 32) as usize;
                    let mut v = self.t.l(self.rac[rac::GLOB], 2 + n);
                    if v == TROU {
                        let c = self.noms[n].clone();
                        let c = self.nom(&c);
                        v = ou!(self.lire(self.rac[rac::GLOBJ], c));
                    }
                    s!(a, self.rac[rac::TYPES + self.type_de(v)]);
                }
                Op::Texte => {
                    decoder!(a, bb, c);
                    s!(a, ou!(self.txt(g!(bb))))
                }
                Op::Coller => {
                    decoder!(a, bb, c);
                    let mut v = g!(bb);
                    for j in 1..c {
                        v = ou!(self.coller(v, g!(bb + j)));
                    }
                    s!(a, v);
                }
                Op::Saut => {
                    decoder!(a, bb, c);
                    saut!((i >> 32) as u32 as i32)
                }
                Op::SautV => {
                    decoder!(a, bb, c);
                    if self.vrai(g!(a)) {
                        saut!(c as i16);
                    }
                }
                Op::SautF => {
                    decoder!(a, bb, c);
                    if !self.vrai(g!(a)) {
                        saut!(c as i16);
                    }
                }
                Op::SautNul => {
                    decoder!(a, bb, c);
                    if g!(a) == NUL {
                        saut!(c as i16);
                    }
                }
                Op::SautPasNul => {
                    decoder!(a, bb, c);
                    if g!(a) != NUL {
                        saut!(c as i16);
                    }
                }
                Op::SautRien => {
                    decoder!(a, bb, c);
                    if matches!(g!(a), NUL | INDEF) || bb != 0 && self.dda(g!(a)) {
                        saut!(c as i16);
                    }
                }
                Op::SautPasRien => {
                    decoder!(a, bb, c);
                    if !(matches!(g!(a), NUL | INDEF) || bb != 0 && self.dda(g!(a))) {
                        saut!(c as i16);
                    }
                }
                Op::SautIndef => {
                    decoder!(a, bb, c);
                    if g!(a) == INDEF {
                        saut!(c as i16);
                    }
                }
                Op::SautPasIndef => {
                    decoder!(a, bb, c);
                    if g!(a) != INDEF {
                        saut!(c as i16);
                    }
                }
                Op::SautLt => {
                    decoder!(a, bb, c);
                    if compare!(g!(a), g!(bb), <, std::cmp::Ordering::Less) {
                        saut!(c as i16);
                    }
                }
                Op::SautLe => {
                    decoder!(a, bb, c);
                    if compare!(g!(a), g!(bb), <=, std::cmp::Ordering::Less | std::cmp::Ordering::Equal) {
                        saut!(c as i16);
                    }
                }
                Op::SautGt => {
                    decoder!(a, bb, c);
                    if compare!(g!(a), g!(bb), >, std::cmp::Ordering::Greater) {
                        saut!(c as i16);
                    }
                }
                Op::SautGe => {
                    decoder!(a, bb, c);
                    if compare!(g!(a), g!(bb), >=, std::cmp::Ordering::Greater | std::cmp::Ordering::Equal) {
                        saut!(c as i16);
                    }
                }
                Op::SautPasLt => {
                    decoder!(a, bb, c);
                    if !compare!(g!(a), g!(bb), <, std::cmp::Ordering::Less) {
                        saut!(c as i16);
                    }
                }
                Op::SautPasLe => {
                    decoder!(a, bb, c);
                    if !compare!(g!(a), g!(bb), <=, std::cmp::Ordering::Less | std::cmp::Ordering::Equal) {
                        saut!(c as i16);
                    }
                }
                Op::SautPasGt => {
                    decoder!(a, bb, c);
                    if !compare!(g!(a), g!(bb), >, std::cmp::Ordering::Greater) {
                        saut!(c as i16);
                    }
                }
                Op::SautPasGe => {
                    decoder!(a, bb, c);
                    if !compare!(g!(a), g!(bb), >=, std::cmp::Ordering::Greater | std::cmp::Ordering::Equal) {
                        saut!(c as i16);
                    }
                }
                Op::SautSeg => {
                    decoder!(a, bb, c);
                    if self.strict(g!(a), g!(bb)) {
                        saut!(c as i16);
                    }
                }
                Op::SautSegI => {
                    decoder!(a, bb, c);
                    let (x, y) = (g!(a), bb as V);
                    if x == y || (est_ref(x) && self.strict(x, y)) {
                        saut!(c as i16);
                    }
                }
                Op::SautSneI => {
                    decoder!(a, bb, c);
                    let (x, y) = (g!(a), bb as V);
                    if x != y && !(est_ref(x) && self.strict(x, y)) {
                        saut!(c as i16);
                    }
                }
                Op::SautSne => {
                    decoder!(a, bb, c);
                    if !self.strict(g!(a), g!(bb)) {
                        saut!(c as i16);
                    }
                }
                Op::SautEg => {
                    decoder!(a, bb, c);
                    if ou!(self.laxiste(g!(a), g!(bb))) {
                        saut!(c as i16);
                    }
                }
                Op::SautNe => {
                    decoder!(a, bb, c);
                    if !ou!(self.laxiste(g!(a), g!(bb))) {
                        saut!(c as i16);
                    }
                }
                Op::SautType => {
                    decoder!(a, bb, c);
                    if self.type_de(g!(a)) == bb {
                        saut!(c as i16);
                    }
                }
                Op::SautPasType => {
                    decoder!(a, bb, c);
                    if self.type_de(g!(a)) != bb {
                        saut!(c as i16);
                    }
                }
                Op::Fermeture => {
                    decoder!(a, bb, c);
                    let k = self.t.l(cs, 2 + (i >> 32) as usize);
                    let h = if val_ent(self.t.l(k, 5)) as u32 & F_FLECHE != 0 { self.t.l(self.cadres.last().unwrap().fon, 7) } else { 0 };
                    s!(a, self.fermeture(k, ctx, g!(0), h));
                }
                Op::CeCadre => {
                    decoder!(a, bb, c);
                    s!(a, self.cadres.last().unwrap().fon)
                }
                Op::Arguments | Op::Reste => {
                    decoder!(a, bb, c);
                    s!(a, self.arguments(a, bb as u32, i as u16 == Op::Reste as u16, c != 0));
                }
                Op::ClesDebut => {
                    decoder!(a, bb, c);
                    let o = g!(bb);
                    let l = ou!(natif::cles_heritees(self, o));
                    s!(a, l);
                    s!(a + 1, ent(0));
                    s!(a + 2, o);
                    s!(a + 3, if self.t.est_objet(o) { self.t.l(o, 1) } else { 0 });
                }
                Op::ClesSuite => {
                    decoder!(a, bb, c);
                    let (l, n) = (g!(bb), val_ent(g!(bb + 1)));
                    if n as u32 >= self.t.l(l, 1) {
                        saut!(c as i16);
                    } else {
                        let x = self.t.l(l, 2 + n as usize);
                        s!(bb + 1, ent(n + 1));
                        // L'objet a changé : une clé supprimée entre-temps n'est plus visitée.
                        let o = g!(bb + 2);
                        if self.t.est_objet(o) && (self.t.l(o, 1) != g!(bb + 3) || self.t.sorte(o) == k::TAB) {
                            let (mut p, mut vu) = (o, false);
                            while est_ref(p) && p != 0 && !vu {
                                vu = self.a_propre(p, x);
                                p = self.proto_de(p);
                            }
                            if !vu {
                                pc = unsafe { pc.sub(1) };
                                continue;
                            }
                        }
                        s!(a, x);
                    }
                }
                Op::IterDebut => {
                    decoder!(a, bb, c);
                    let o = g!(bb);
                    // Tableau ordinaire : parcouru sur place. Sinon a = itérateur, a+1 = sa méthode `next`.
                    let (x, y) = ou!(objets::iterer(self, o));
                    s!(a, x);
                    s!(a + 1, y);
                }
                Op::IterSuite => {
                    decoder!(a, bb, c);
                    let (l, n) = (g!(bb), g!(bb + 1));
                    if est_ent(n) && self.simple(l) {
                        let n = val_ent(n);
                        if n as u32 >= self.t.l(l, 4) {
                            s!(bb + 2, INDEF);
                            saut!(c as i16);
                        } else {
                            let v = self.el(l, n as u32);
                            s!(a, if v == TROU { INDEF } else { v });
                            s!(bb + 1, ent(n + 1));
                        }
                    } else {
                        let mut n = n;
                        let Ok(v) = objets::iter_suivant(self, l, &mut n) else {
                            // Un itérateur en panne ne se ferme pas.
                            s!(bb + 1, FAUX);
                            leve!();
                        };
                        match v {
                            Ok(v) => s!(a, v),
                            Err(v) => {
                                s!(bb + 1, FAUX);
                                s!(bb + 2, v);
                                saut!(c as i16);
                            }
                        }
                    }
                }
                Op::IterReste => {
                    decoder!(a, bb, c);
                    let l = self.tableau(0);
                    let (o, mut n) = (g!(bb), g!(bb + 1));
                    // Vidé, ou en panne : plus rien à refermer ensuite.
                    s!(bb + 1, FAUX);
                    if n != FAUX {
                        while let Ok(v) = ou!(objets::iter_suivant(self, o, &mut n)) {
                            self.pousser(l, v);
                        }
                    }
                    s!(a, l);
                }
                Op::IterFermer => {
                    decoder!(a, bb, c);
                    // c : une exception est en cours, elle prime sur celle de `return`. Le registre b la
                    // contient : le `return()` d'un générateur n'en est pas une.
                    let c = if c != 0 && bb != 0 && g!(bb) == self.rac[rac::SENT] { 0 } else { c };
                    let (o, n) = (g!(a), g!(a + 1));
                    if !est_ent(n) && n != FAUX {
                        let avant = self.rac[rac::LEVE];
                        let f = self.lire(o, self.rac[rac::A_RETURN]).and_then(|f| if matches!(f, INDEF | NUL) { Ok(None) } else { self.appeler(f, o, &[]).map(Some) });
                        if c != 0 {
                            self.rac[rac::LEVE] = avant;
                        } else if ou!(f).is_some_and(|r| !self.t.est_objet(r)) {
                            self.erreur("TypeError: iterator.return() did not return an object");
                            leve!();
                        }
                    }
                }
                Op::IterAsync => {
                    decoder!(a, bb, c);
                    let o = g!(bb);
                    let f = ou!(self.lire(o, self.rac[rac::S_ASYNC]));
                    let (x, y) = if matches!(f, INDEF | NUL) {
                        ou!(objets::iterer(self, o))
                    } else {
                        let x = ou!(self.appeler(f, o, &[]));
                        let n = ou!(self.lire(x, self.rac[rac::A_NEXT]));
                        (x, if est_ent(n) { INDEF } else { n })
                    };
                    s!(a + 2, bool_v(matches!(f, INDEF | NUL)));
                    s!(a, x);
                    s!(a + 1, y);
                }
                Op::IterAsyncSuite => {
                    decoder!(a, bb, c);
                    // Itérateur ordinaire : sa valeur sera attendue comme le résultat d'un itérateur asynchrone.
                    let (o, mut n) = (g!(bb), g!(bb + 1));
                    if est_ent(n) {
                        let v = ou!(objets::iter_suivant(self, o, &mut n));
                        s!(bb + 1, n);
                        let (v, fini) = match v { Ok(v) => (v, false), Err(v) => (v, true) };
                        s!(a, self.resultat(v, fini));
                    } else {
                        s!(a, ou!(self.appeler(n, o, &[])));
                    }
                }
                Op::Deleguer => {
                    decoder!(a, bb, c);
                    let (v, o, n) = (g!(a), g!(bb), g!(bb + 1));
                    let r = if c == 0 { objets::delegue(self, o, n, v) } else { objets::delegue_erreur(self, o, n, v, c == 2) };
                    if est_ent(n) && self.t.est(o, k::TAB) { s!(bb + 1, ent(val_ent(n) + 1)) }
                    s!(a, ou!(r));
                }
                Op::AppelEtale => {
                    decoder!(a, bb, c);
                    ranger!();
                    if self.t.haut > self.t.limite {
                        self.ramasser(false);
                    }
                    let bas = self.cadres.last().unwrap().base + a as u32;
                    let l = self.pl(bas + 2);
                    // Le tableau peut dépasser les registres de l'appelant : appel au-dessus de lui.
                    let h = self.cadres.last().unwrap().haut;
                    let (f, mut ceci) = (self.pl(bas), self.pl(bas + 1));
                    if c == 2 {
                        // `eval(...x)` reste un eval direct.
                        self.eval_direct = self.est_eval(f);
                        if self.eval_direct {
                            ceci = g!(0);
                        }
                    }
                    self.pw(h, f);
                    self.pw(h + 1, ceci);
                    let n = ou!(self.deverser(h + 2, l));
                    match self.entrer(h, n, bb as u16, if c == 1 { f } else { 0 }) {
                        Ok(None) => charger!(),
                        Ok(Some(v)) => {
                            charger!();
                            s!(bb, v);
                        }
                        Err(()) => leve!(),
                    }
                }
                Op::SuperAppel => {
                    decoder!(a, bb, c);
                    let h = *self.cadres.last().unwrap();
                    // `c` : constructeur et `new.target` pris dans deux registres (appel par une liaison partagée).
                    let (fon, nt) = if c != 0 { (g!(bb), g!(bb + 1)) } else { (h.fon, h.nt) };
                    if g!(a) != TROU || nt == 0 {
                        self.erreur(if nt == 0 { "SyntaxError: non géré : super() dans une fonction fléchée" } else { "ReferenceError: Super constructor may only be called once" });
                        leve!();
                    }
                    ranger!();
                    let (f, l) = (self.proto_de(fon), g!(bb + 2));
                    if !self.appelable(f) {
                        self.erreur("TypeError: Super constructor is not a constructor");
                        leve!();
                    }
                    self.pw(h.haut, f);
                    self.pw(h.haut + 1, INDEF);
                    let n = ou!(self.deverser(h.haut + 2, l));
                    match self.entrer(h.haut, n, a as u16, nt) {
                        Ok(None) => charger!(),
                        Ok(Some(v)) => {
                            charger!();
                            s!(a, v);
                        }
                        Err(()) => leve!(),
                    }
                }
                Op::Classe => {
                    decoder!(a, bb, c);
                    let (f, p) = (g!(a), g!(bb));
                    let mut proto = self.rac[rac::P_OBJ];
                    if c != 0 {
                        if p == NUL {
                            proto = NUL;
                        } else {
                            if !self.constructeur(p) {
                                self.erreur("TypeError: Class extends value is not a constructor or null");
                                leve!();
                            }
                            proto = ou!(self.lire(p, self.rac[rac::A_PROTOTYPE]));
                            if proto != NUL && !self.t.est_objet(proto) {
                                self.erreur("TypeError: Class extends value does not have a valid prototype property");
                                leve!();
                            }
                            self.changer_proto(f, p);
                        }
                    }
                    let fo = self.forme_racine(proto, 4);
                    let o = self.objet_de(fo);
                    self.definir(o, self.rac[rac::A_CONSTRUCTOR], f, CACHEE);
                    self.t.ev(f, 6, o);
                    self.t.ev(f, 7, o);
                    s!(a + 1, o);
                }
                op @ (Op::DefMethode | Op::DefGet | Op::DefSet) => {
                    decoder!(a, bb, c);
                    let (o, x, f) = (g!(a), g!(bb), g!(c & 0x7fff));
                    let x = ou!(self.cle(x));
                    // `static ['prototype']()` : la propriété d'une classe n'est pas redéfinissable.
                    if x == self.rac[rac::A_PROTOTYPE] && self.t.est(o, k::FON) {
                        self.erreur("TypeError: Classes may not have a static property named 'prototype'");
                        leve!();
                    }
                    let mut dr = if c & 0x8000 != 0 { 0 } else { CACHEE };
                    // Une méthode privée ne se réécrit pas.
                    if op == Op::DefMethode && self.prive(x) {
                        dr |= LECTURE;
                    }
                    if val_ent(self.t.l(self.t.l(f, 3), 5)) as u32 & F_METHODE != 0 {
                        self.t.ev(f, 7, o);
                    }
                    if self.propre(f, self.rac[rac::A_NAME]).is_none() && self.t.l(self.t.l(self.t.l(f, 3), 6), 1) == 0 {
                        let n = if self.prive(x) { self.t.l(x, 2) } else if self.t.sorte(x) == k::SYM { let d = self.t.l(x, 2); if d == INDEF { self.rac[rac::T_VIDE] } else { let s = self.rust(d); self.t.texte(&format!("[{s}]")) } } else { x };
                        let n = if op == Op::DefMethode {
                            n
                        } else {
                            let s = format!("{} {}", if op == Op::DefGet { "get" } else { "set" }, self.rust(n));
                            self.t.texte(&s)
                        };
                        self.definir(f, self.rac[rac::A_NAME], n, CACHEE | LECTURE);
                    }
                    if op == Op::DefMethode {
                        self.redefinir(o, x, f, dr);
                    } else {
                        objets::def_accesseur(self, o, x, if op == Op::DefGet { (f, INDEF) } else { (INDEF, f) }, dr);
                    }
                }
                Op::Cle => {
                    decoder!(a, bb, c);
                    s!(a, ou!(self.cle(g!(bb))));
                }
                Op::PoserChamps => {
                    decoder!(a, bb, c);
                    let (f, o) = (g!(a), g!(bb));
                    self.t.ev(f, 7, o);
                    if c == 0 {
                        self.definir(o, self.rac[rac::S_CHAMPS], f, CACHEE);
                    }
                }
                Op::Champs => {
                    decoder!(a, bb, c);
                    let o = self.t.l(self.cadres.last().unwrap().fon, 7);
                    if let Some(f) = self.propre(o, self.rac[rac::S_CHAMPS]) {
                        self.acces = (f, g!(0), [0; 4], 0);
                        jouer!(u16::MAX)
                    }
                }
                Op::LireSuper => {
                    decoder!(a, bb, c);
                    let (h, x) = (self.t.l(self.cadres.last().unwrap().fon, 7), g!(bb));
                    // La base est prise avant que la clé ne soit convertie, qui peut la changer.
                    let p = if h == 0 { NUL } else { self.proto_de(h) };
                    self.sans_gc += 1;
                    let x = self.cle(x);
                    self.sans_gc -= 1;
                    let x = ou!(x);
                    if h != 0 && p == NUL {
                        self.erreur("TypeError: Cannot read properties of null (super)");
                        leve!();
                    }
                    let v = if p == NUL { INDEF } else { ou!(self.lire_(p, x)) };
                    if v == MARQUE {
                        if self.acces.3 == 0 { self.acces.1 = g!(0) }
                        jouer!(a as u16)
                    }
                    s!(a, v);
                }
                Op::EcrireSuper => {
                    decoder!(a, bb, c);
                    let (h, x, v) = (self.t.l(self.cadres.last().unwrap().fon, 7), g!(a), g!(bb));
                    let p = if h == 0 { NUL } else { self.proto_de(h) };
                    self.sans_gc += 1;
                    let x = self.cle(x);
                    self.sans_gc -= 1;
                    let x = ou!(x);
                    if h != 0 && p == NUL {
                        self.erreur("TypeError: Cannot set properties of null (super)");
                        leve!();
                    }
                    let o = g!(0);
                    let r = self.ecrire_(if p == NUL { o } else { p }, x, v, o);
                    if ou!(self.tolerer(r)) == MARQUE { jouer!(u16::MAX) }
                }
                Op::VerifGlobal => {
                    let n = (i >> 32) as usize;
                    if self.t.l(self.rac[rac::GLOB], 2 + n) == TROU {
                        if ou!(self.global_absent(n)) == MARQUE {
                            ou!(self.jouer());
                        }
                    }
                }
                Op::CibleEval => {
                    decoder!(a, bb, c);
                    s!(a, self.cible_eval);
                    self.cible_eval = INDEF;
                }
                Op::NouvCible => {
                    decoder!(a, bb, c);
                    let n = self.cadres.last().unwrap().nt;
                    s!(a, if n == 0 { INDEF } else { n });
                }
                Op::Regex => {
                    decoder!(a, bb, c);
                    let (x, y) = (self.t.l(cs, 2 + bb), self.t.l(cs, 2 + c));
                    s!(a, ou!(crate::texte::regex_neuve(self, x, y)));
                }
                Op::ResteObj => {
                    decoder!(a, bb, c);
                    let (x, l) = (g!(bb), (0..c).map(|j| g!(bb + 1 + j)).collect::<Vec<_>>());
                    let o = self.objet();
                    if matches!(x, INDEF | NUL) {
                        self.erreur("TypeError: Cannot destructure 'undefined' or 'null'");
                        leve!();
                    }
                    for x in ou!(objets::cles_enum(self, x)).into_iter().zip(std::iter::repeat(x)) {
                        let (cle, x) = x;
                        if !l.contains(&cle) {
                            let v = ou!(self.lire(x, cle));
                            self.definir(o, cle, v, 0);
                        }
                    }
                    s!(a, o);
                }
                Op::GenDebut => {
                    decoder!(a, bb, c);
                    ranger!();
                    let f = self.cadres.last().unwrap().fon;
                    let p = self.prototype(f);
                    let p = if self.t.est_objet(p) { p } else { self.rac[if a != 0 { rac::P_AGEN } else { rac::P_GEN }] };
                    let fo = self.forme_racine(p, 1);
                    let o = self.objet_de(fo);
                    let x = self.t.vals(gen::N, 0);
                    self.t.ev(x, gen::CIBLE, o);
                    self.definir(o, self.rac[rac::S_INTERNE], x, CACHEE);
                    self.suspendre(x, u16::MAX);
                    self.t.e(x, gen::ETAT, ent(0));
                    let mut v = o;
                    if a != 0 {
                        let h = self.rac[rac::AIDE_AGEN];
                        v = ou!(self.appeler(h, INDEF, &[o]));
                    }
                    rendre!(v)
                }
                Op::Ceder => {
                    decoder!(a, bb, c);
                    ranger!();
                    let x = self.cadres.last().unwrap().gen;
                    let v = g!(bb);
                    self.suspendre(x, a as u16);
                    // `yield*` ordinaire : le résultat de l'itérateur intérieur passe tel quel.
                    rendre!(if c != 0 { v } else { self.resultat(v, false) })
                }
                op @ (Op::GenRendre | Op::GenFin) => {
                    decoder!(a, bb, c);
                    let x = self.cadres.last().unwrap().gen;
                    self.t.e(x, gen::ETAT, ent(2));
                    let mut v = g!(a);
                    if op == Op::GenFin {
                        if v != self.rac[rac::SENT] {
                            self.rac[rac::LEVE] = v;
                            leve!();
                        }
                        v = self.rac[rac::SENT_V];
                    }
                    rendre!(self.resultat(v, true))
                }
                Op::Relancer => {
                    decoder!(a, bb, c);
                    let v = g!(a);
                    if v == self.rac[rac::SENT] {
                        self.rac[rac::LEVE] = v;
                        leve!();
                    }
                }
                Op::AsyncDebut => {
                    decoder!(a, bb, c);
                    let x = self.t.vals(gen::N, 0);
                    let p = crate::promesse::neuve(self);
                    self.t.ev(x, gen::CIBLE, p);
                    self.t.e(x, gen::ETAT, ent(0));
                    self.cadres.last_mut().unwrap().gen = x;
                }
                Op::Attendre => {
                    decoder!(a, bb, c);
                    ranger!();
                    let x = self.cadres.last().unwrap().gen;
                    let premier = self.t.l(x, gen::ETAT) == ent(0);
                    let v = g!(bb);
                    // Une erreur en lisant `then` se lève ici, avant de suspendre.
                    let p = ou!(crate::promesse::de(self, v));
                    self.suspendre(x, a as u16);
                    crate::promesse::enchainer_gen(self, p, x);
                    rendre!(if premier { self.t.l(x, gen::CIBLE) } else { INDEF })
                }
                op @ (Op::AsyncRendre | Op::AsyncRejeter) => {
                    decoder!(a, bb, c);
                    ranger!();
                    let x = self.cadres.last().unwrap().gen;
                    let premier = self.t.l(x, gen::ETAT) == ent(0);
                    let (p, v) = (self.t.l(x, gen::CIBLE), g!(a));
                    self.t.e(x, gen::ETAT, ent(2));
                    if op == Op::AsyncRendre { crate::promesse::resoudre(self, p, v) } else { crate::promesse::regler(self, p, 2, v) }
                    rendre!(if premier { p } else { INDEF })
                }
                Op::Emballer => {
                    decoder!(a, bb, c);
                    // Dans un générateur asynchrone, `await x` cède [x] marqué.
                    let l = self.objet_de(self.rac[rac::FORMES + 1]);
                    let n = self.nom("\u{1}attendre");
                    self.definir(l, n, g!(bb), 0);
                    s!(a, l);
                }
                Op::Racine => {
                    decoder!(a, bb, c);
                    s!(a, self.rac[bb | c << 16]);
                }
                Op::Proto => {
                    decoder!(a, bb, c);
                    let (o, p) = (g!(a), g!(bb));
                    if self.t.est_objet(p) || p == NUL {
                        self.changer_proto(o, p);
                    }
                }
                Op::GlobalVar => {
                    decoder!(a, bb, c);
                    let n = (i >> 32) as u32;
                    if self.t.l(self.rac[rac::GLOB], 2 + n as usize) == TROU {
                        // Un accesseur ou une propriété à attributs particuliers reste en place.
                        let nom = self.noms[n as usize].clone();
                        let (cle, g) = (self.nom(&nom), self.rac[rac::GLOBJ]);
                        // Une fonction déclarée reprend une propriété configurable en propriété ordinaire.
                        let reprise = a & 2 != 0 && self.case(self.t.l(g, 1), cle).is_some_and(|c| c & FIXE == 0);
                        if reprise {
                            self.supprimer(g, cle);
                        }
                        if reprise || self.propre(g, cle).is_none() {
                            self.t.e(self.rac[rac::GLOB], 2 + n as usize, INDEF);
                        } else {
                            continue;
                        }
                    }
                    if a & 1 != 0 {
                        self.globales_fixes.insert(n);
                    }
                }
                Op::ConstErreur => {
                    self.erreur("TypeError: Assignment to constant variable.");
                    leve!();
                }
                Op::Lever => {
                    decoder!(a, bb, c);
                    self.rac[rac::LEVE] = g!(a);
                    leve!();
                }
                Op::Essayer => {
                    decoder!(a, bb, c);
                    let p = unsafe { pc.offset_from(debut) } as i64 + (i >> 32) as u32 as i32 as i64;
                    self.essais.push(Essai { cadre: self.cadres.len() as u32, pc: p as u32, ctx });
                }
                Op::FinEssai => {
                    decoder!(a, bb, c);
                    let n = self.essais.len() - a;
                    self.essais.truncate(n);
                }
                Op::Attrape => {
                    decoder!(a, bb, c);
                    s!(a, std::mem::replace(&mut self.rac[rac::LEVE], 0))
                }
                Op::Verifier => {
                    decoder!(a, bb, c);
                    if g!(a) == TROU {
                        self.erreur("ReferenceError: Cannot access variable before initialization");
                        leve!();
                    }
                }
                Op::NonGere => {
                    decoder!(a, bb, c);
                    let m = self.t.l(cs, 2 + (i >> 32) as usize);
                    let m = self.rust(m);
                    self.erreur(&m);
                    leve!();
                }
            }
        }
    }
    #[cold]
    fn controler_duree(&mut self) -> Result<(), ()> {
        self.carburant = 1 << 20;
        if self.echeance.is_some_and(|e| std::time::Instant::now() > e) || self.arret.as_ref().is_some_and(|a| a.load(std::sync::atomic::Ordering::Relaxed)) {
            return Err(self.erreur("Error: script interrompu : trop long"));
        }
        Ok(())
    }
    /// Variable globale sans valeur : propriété de `globalThis` ou de ses prototypes, sinon erreur.
    #[cold]
    fn global_absent(&mut self, n: usize) -> Res {
        let s = self.noms[n].clone();
        let (c, g) = (self.nom(&s), self.rac[rac::GLOBJ]);
        if let Trouve::Absent = self.trouver(g, c) {
            let f = self.rac[rac::NOMMEUR];
            if f != 0 {
                self.acces = (f, INDEF, [c, 0, 0, 0], 1);
                return Ok(MARQUE);
            }
            return Err(self.erreur(&format!("ReferenceError: {s} is not defined")));
        }
        self.lire_(g, c)
    }
    /// Mise bout à bout ; un texte ne dépasse jamais la taille admise par V8.
    #[inline]
    pub fn coller(&mut self, a: R, b: R) -> Res {
        if self.t.l(a, 1) + self.t.l(b, 1) > TEXTE_MAX {
            return Err(self.erreur("RangeError: Invalid string length"));
        }
        Ok(self.t.concat(a, b))
    }
    #[inline(never)]
    fn ajouter(&mut self, x: V, y: V) -> Res {
        if let (Some(a), Some(b)) = (self.reel_de(x), self.reel_de(y)) {
            return Ok(self.t.nombre(a + b));
        }
        let (x, y) = (self.primitif(x, 0)?, self.primitif(y, 0)?);
        if self.t.est_texte(x) || self.t.est_texte(y) {
            let a = self.txt(x)?;
            let b = self.txt(y)?;
            return self.coller(a, b);
        }
        grand::operer(self, Op::Add, x, y)
    }
}
impl Drop for Vm {
    fn drop(&mut self) {
        #[cfg(feature = "compter")]
        self.bilan_temps();
        // SAFETY : même disposition qu'à l'allocation.
        unsafe { std::alloc::dealloc(self.pile.cast(), std::alloc::Layout::array::<u32>(PILE + 65536).unwrap()) }
    }
}
impl Default for Vm {
    fn default() -> Self {
        Self::new()
    }
}
/// Longueur maximale d'un texte, celle de V8.
pub const TEXTE_MAX: u32 = (1 << 29) - 24;
pub fn ecrire_nombre(x: f64) -> String {
    ryu_js::Buffer::new().format(x).to_string()
}
