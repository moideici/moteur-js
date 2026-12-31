//! Instructions : 8 octets fixes, `op a b c` sur 16 bits chacun, `b` et `c` formant au besoin un
//! mot de 32 bits. Les registres sont relatifs au cadre ; r0 = this, r1… = paramètres.
#[derive(Clone, Copy, PartialEq, Debug)]
#[repr(u16)]
pub enum Op {
    /// a ← constante k[bc]
    Const,
    /// a ← valeur immédiate bc
    Imm,
    Copie,
    LireGlobal,
    EcrireGlobal,
    LireCtx,
    EcrireCtx,
    OuvrirCtx,
    FermerCtx,
    /// Nouvelle copie du contexte courant (variables de boucle capturées).
    CopierCtx,
    NeufObj,
    NeufTab,
    Pousser,
    EtalerTab,
    EtalerObj,
    /// a ← b.[cache c]
    Lire,
    /// a.[cache c] ← b
    Ecrire,
    Definir,
    Longueur,
    LireEl,
    EcrireEl,
    DefinirEl,
    SupprimerEl,
    Dans,
    InstanceDe,
    /// a ← r[b](this = r[b+1], r[b+2]… ; c arguments)
    Appel,
    Construire,
    Rendre,
    RendreIndef,
    Add,
    Sous,
    Mult,
    Div,
    Mod,
    Puis,
    Et,
    Ou,
    Oux,
    Gauche,
    Droite,
    DroiteNS,
    /// Second opérande : entier immédiat c.
    AddI,
    EtK,
    Lt,
    Le,
    Gt,
    Ge,
    Eg,
    Ne,
    Seg,
    Sne,
    Non,
    Neg,
    Num,
    NonBits,
    TypeDe,
    TypeDeGlobal,
    Texte,
    /// a ← r[b] + … (c textes)
    Coller,
    Saut,
    SautV,
    SautF,
    SautNul,
    SautPasNul,
    /// nullish
    SautRien,
    SautPasRien,
    SautIndef,
    SautPasIndef,
    /// saut relatif c si comparaison (a, b)
    SautLt,
    SautLe,
    SautGt,
    SautGe,
    SautPasLt,
    SautPasLe,
    SautPasGt,
    SautPasGe,
    SautSeg,
    SautSne,
    /// Comparaison stricte à la valeur immédiate b.
    SautSegI,
    SautSneI,
    /// `LireCtx` puis `Verifier`.
    LireCtxV,
    /// `Appel` avec `this` indéfini.
    AppelNu,
    SautEg,
    SautNe,
    /// saut c si typeof r[a] est (n'est pas) la sorte b
    SautType,
    SautPasType,
    Fermeture,
    CeCadre,
    Arguments,
    Reste,
    /// a, a+1 : clés, position ; b : objet
    ClesDebut,
    /// a ← clé suivante de l'itération b, sinon saut c
    ClesSuite,
    IterDebut,
    IterSuite,
    Lever,
    Essayer,
    FinEssai,
    Attrape,
    NonGere,
    /// r[a] appelée avec le tableau r[a+2] pour arguments, résultat dans b ; c : `new`.
    AppelEtale,
    /// a : constructeur (prototype rendu dans a+1), b : parent, c : y en a-t-il un.
    Classe,
    /// a : objet, b : clé, c : fonction ; bit 15 de c : énumérable.
    DefMethode,
    DefGet,
    DefSet,
    /// Clé calculée → nom de propriété.
    Cle,
    /// Initialise les champs de `this` d'après la classe de la méthode en cours.
    Champs,
    /// a : fonction r[a+1] des champs, pour le prototype r[b] et le constructeur r[c].
    PoserChamps,
    /// a ← super(…) ; r[b] : place de la fonction, r[b+2] : tableau d'arguments.
    SuperAppel,
    /// a ← super[r[b]]
    LireSuper,
    NouvCible,
    /// a ← `new.target` de l'appelant de l'eval direct.
    CibleEval,
    /// super[a] = b
    EcrireSuper,
    /// Mode strict : la variable globale n doit exister.
    VerifGlobal,
    /// a ← expression régulière (constantes b et c)
    Regex,
    /// a ← copie de b sauf les clés r[b+1]… (c clés)
    ResteObj,
    /// a ← reste de l'itération b
    IterReste,
    IterFermer,
    GenDebut,
    AsyncDebut,
    /// a ← liaison c de la table de liens b.
    LireImport,
    /// a ← nom privé neuf, décrit par la constante bc.
    NouveauPrive,
    /// L'objet a doit porter en propre le nom privé b.
    Marque,
    /// Pose sur a le nom privé b, absent jusque-là ; c : vérifie seulement l'absence.
    Marquer,
    /// a doit être le résultat d'un itérateur : un objet.
    VerifIterateur,
    /// Délégation finie après une exception ou un retour (b) : un retour rend a.
    DelegueRetour,
    /// a ← clé bb convertie, sauf si l'objet c est `null` ou `undefined` (la lecture lèvera d'abord).
    CleDe,
    /// `Dans` pour un `with` : `Symbol.unscopables` compte.
    DansAvec,
    /// a ← la fonction qui réalise `import()`.
    Importateur,
    /// a ← valeur reçue à la reprise, b : valeur cédée
    Ceder,
    Attendre,
    /// Fin d'une fonction asynchrone : résout ou rejette sa promesse.
    AsyncRendre,
    AsyncRejeter,
    GenRendre,
    GenFin,
    /// Un `return()` reçu par un générateur ne s'attrape pas.
    Relancer,
    Proto,
    /// Variable globale déclarée : undefined si elle n'existe pas.
    GlobalVar,
    /// Prochain résultat d'un itérateur asynchrone : a ← r[b].next()
    IterAsync,
    IterAsyncSuite,
    /// `yield*` : a ← résultat de `next(a)` ; c = 1 : a est l'exception reçue.
    Deleguer,
    Emballer,
    ConstErreur,
    /// Lève si r[a] n'est pas encore initialisée (`let` lu trop tôt).
    Verifier,
    /// a ← r[b], a+1 ← r[c]
    Copie2,
    /// a ← { … } : valeurs et leur nombre dans b (voir `plage`), noms dans les caches c, c+1…
    LitObj,
    /// a ← [ … ] : b comme `LitObj`.
    LitTab,
    /// `switch` sur r[a] à cas constants, dont les tests occupent les c instructions suivantes : le chemin
    /// rapide retient la branche de chaque valeur ; sans lui, on passe aux tests.
    Aiguille,
    /// Comme `Appel`, pour `eval(…)` écrit tel quel : l'eval d'origine y reçoit le `this` de l'appelant.
    EvalDirect,
    /// a ← `ToNumeric(b)` (avant `x++`).
    Numerique,
    /// a ← b ± 1 (c : le pas), nombre ou `BigInt`.
    Inc,
    /// Sans effet : la constante bc liste les variables visibles de l'eval direct qui suit.
    PorteeEval,
    /// a ← racine bc (aides internes du moteur).
    Racine,
    /// `Appel` en position terminale (option) : b : place de l'appel, c : nombre d'arguments, bit 15 :
    /// `this` indéfini, bit 14 : écrit `eval(…)`. Suivi d'un `Rendre a`, qui sert quand l'appel reste ordinaire.
    AppelTerminal,
}
#[inline(always)]
pub fn ins(op: Op, a: u16, b: u16, c: u16) -> u64 {
    op as u64 | (a as u64) << 16 | (b as u64) << 32 | (c as u64) << 48
}
#[inline(always)]
pub fn ins32(op: Op, a: u16, x: u32) -> u64 {
    op as u64 | (a as u64) << 16 | (x as u64) << 32
}
/// Suite de registres dans un seul opérande : premier (10 bits), nombre (6 bits).
pub const PLAGE_MAX: usize = 32;
#[inline(always)]
pub fn plage(b: usize) -> (usize, usize) {
    (b & 1023, b >> 10)
}
/// Mots par entrée de cache : clé, puis deux fois (forme, case, porteur), et l'époque des prototypes.
pub const CACHE: usize = 8;
/// Case : place, plus ces drapeaux.
pub const LIGNE: u32 = 1 << 20;
pub const HERITE: u32 = 1 << 21;
/// Écriture qui ajoute la propriété : `porteur` est la forme d'arrivée.
pub const AJOUT: u32 = 1 << 22;
/// La case contient un accesseur.
pub const MUTEUR: u32 = 1 << 23;

pub const F_ARGUMENTS: u32 = 1;
pub const F_FLECHE: u32 = 2;
pub const F_NON_GERE: u32 = 4;
pub const F_RESTE: u32 = 8;
/// Non stricte : `this` absent devient `globalThis`.
pub const F_LAXE: u32 = 16;
/// Constructeur de classe.
pub const F_CLASSE: u32 = 32;
pub const F_DERIVE: u32 = 64;
pub const F_GEN: u32 = 128;
pub const F_ASYNC: u32 = 256;
/// Méthode : ne se construit pas.
pub const F_METHODE: u32 = 512;
/// Jamais appelée : instructions serrées, et de ses caches seuls les noms. Voir `Vm::eveiller`.
pub const F_DORT: u32 = 1024;

/// Forme compacte d'instructions, pour les fonctions qui dorment (la plupart de celles d'une page) :
/// code, largeurs des trois opérandes (nul, un octet, deux, 0xffff), puis leurs octets.
pub fn serrer(ins: &[u64]) -> Vec<u8> {
    let mut o = Vec::with_capacity(ins.len() * 5);
    for &i in ins {
        debug_assert!(i & 0xffff < 256);
        let t = o.len();
        o.extend([i as u8, 0]);
        for n in 0..3 {
            let x = (i >> (16 * (n + 1))) as u16;
            let l = match x {
                0 => 0,
                0xffff => 3,
                1..=0xff => {
                    o.push(x as u8);
                    1
                }
                _ => {
                    o.extend(x.to_le_bytes());
                    2
                }
            };
            o[t + 1] |= l << (2 * n);
        }
    }
    o
}
pub fn desserrer(b: &[u8]) -> Vec<u64> {
    let mut o = Vec::with_capacity(b.len() / 3);
    let mut b = b.iter().copied();
    while let (Some(op), Some(t)) = (b.next(), b.next()) {
        let mut i = op as u64;
        for n in 0..3 {
            let x = match t >> (2 * n) & 3 {
                0 => 0,
                1 => b.next().unwrap_or(0) as u16,
                2 => u16::from_le_bytes([b.next().unwrap_or(0), b.next().unwrap_or(0)]),
                _ => 0xffff,
            };
            i |= (x as u64) << (16 * (n + 1));
        }
        o.push(i);
    }
    o
}

/// Fonction compilée, avant installation dans le tas.
pub struct Fonction {
    pub ins: Vec<u64>,
    pub consts: Vec<Constante>,
    pub caches: Vec<u32>,
    pub registres: u16,
    pub params: u16,
    pub longueur: u16,
    pub drapeaux: u32,
    pub nom: String,
    pub source: (u32, u32),
}
#[derive(Clone, PartialEq)]
pub enum Constante {
    Texte(String),
    /// Texte qui n'est pas de l'Unicode valide.
    Texte16(Vec<u16>),
    /// Textes d'un gabarit étiqueté, interprétés puis bruts.
    Gabarit(Vec<Option<String>>, Vec<String>),
    Reel(u64),
    /// `BigInt`, en décimal.
    Grand(String),
    Fonction(usize),
}
/// Programme : fonctions[0] est le script ; les caches désignent des noms de `noms`.
pub struct Programme {
    pub fonctions: Vec<Fonction>,
    pub noms: Vec<String>,
    pub non_geres: Vec<String>,
    /// Eval global : noms que le code déclare sur l'objet global, et s'il s'agit de fonctions.
    pub declare: Vec<(String, bool)>,
}
