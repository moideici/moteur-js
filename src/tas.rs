//! Tas : une réserve de 4 Gio d'adresses (non allouée), dans laquelle toute référence est un
//! décalage de 32 bits. Rien n'y dépend de l'adresse de la réserve : on peut donc écrire le tas tel
//! quel dans un fichier et le relire ailleurs, l'adressage aléatoire du système restant actif.
//! Une référence abîmée ne peut pas non plus désigner une adresse hors de la réserve.
//!
//! Valeur (32 bits) : `…1` entier 31 bits ; `…000` référence ; `…010` constante.
//! Ramassage : jeune génération copiée vers l'ancienne, ancienne recopiée d'une moitié à l'autre.
//! Il n'a lieu qu'aux points sûrs de l'interpréteur ; le code natif n'a donc rien à protéger.
use std::ffi::{c_int, c_void};

pub type V = u32;
pub type R = u32;
pub const INDEF: V = 2;
pub const NUL: V = 10;
pub const FAUX: V = 18;
pub const VRAI: V = 26;
/// Trou d'un tableau, variable non initialisée.
pub const TROU: V = 34;
/// Rendu par une lecture qui demande d'appeler un accesseur ou un piège (voir `Vm::acces`).
pub const MARQUE: V = 42;

#[inline(always)]
pub const fn ent(i: i32) -> V {
    ((i as u32) << 1) | 1
}
#[inline(always)]
pub const fn est_ent(v: V) -> bool {
    v & 1 != 0
}
#[inline(always)]
pub const fn val_ent(v: V) -> i32 {
    (v as i32) >> 1
}
#[inline(always)]
pub const fn est_ref(v: V) -> bool {
    v & 7 == 0
}
#[inline(always)]
pub const fn bool_v(b: bool) -> V {
    if b { VRAI } else { FAUX }
}
#[inline(always)]
pub const fn tient(i: i64) -> bool {
    i >= -(1 << 30) && i < (1 << 30)
}

/// Sorte de cellule (octet bas du premier mot). Mots suivants entre crochets.
pub mod k {
    /// [forme, débordement, cases…]
    pub const OBJ: u8 = 1;
    /// [forme, débordement, éléments, longueur]
    pub const TAB: u8 = 2;
    /// [forme, débordement, code | natif, contexte, this, prototype, objet d'origine (`super`)]
    pub const FON: u8 = 3;
    /// [forme, débordement, table, vivants, utilisés, époque]
    pub const MAP: u8 = 4;
    /// [forme, débordement, VALS du tampon, décalage, longueur, genre] : tableau typé ou `DataView`.
    pub const VUE: u8 = 5;
    /// [forme, débordement, cible, gestionnaire] ; la forme est commune et ne sert à aucun cache.
    pub const PROXY: u8 = 6;
    /// [capacité, valeurs…]
    pub const VALS: u8 = 7;
    /// [longueur, empreinte, octets latin-1…]
    pub const T8: u8 = 8;
    /// [longueur, empreinte, unités utf-16…]
    pub const T16: u8 = 9;
    /// [longueur, gauche, droite] ; aplatie : [longueur, texte, 0]
    pub const CORDE: u8 = 10;
    /// [empreinte, description, privé]
    pub const SYM: u8 = 11;
    /// [vide, f64]
    pub const NUM: u8 = 12;
    /// [parent, variables…]
    pub const CTX: u8 = 13;
    /// [proto, parent, clé, case|drapeaux, nombre, cases en ligne, transitions, table, clés] ; nombres étiquetés
    pub const FORME: u8 = 14;
    /// [octets, données brutes…]
    pub const BRUT: u8 = 15;
    /// [instructions, constantes, caches, registres|paramètres, drapeaux, nom, forme initiale, cases conseillées, source début, source fin]
    pub const CODE: u8 = 16;
    /// Cellule déplacée : [nouvelle place]
    pub const PARTIE: u8 = 17;
    /// `BigInt` : [nombre de mots, signe, mots…]
    pub const BIG: u8 = 18;
}
pub const RETENUE: u32 = 1 << 8;
/// Texte unique : comparable par référence.
pub const ATOME: u32 = 1 << 9;
/// Sert de prototype : le modifier périme les caches.
pub const PROTO: u32 = 1 << 10;

/// Forme propre à un seul objet : sa table fait foi.
pub const DICO: u32 = 1 << 11;
/// Objet non extensible.
pub const INEXT: u32 = 1 << 12;
/// `globalThis` : ses propriétés sont les variables globales.
pub const GLOBAL: u32 = 1 << 13;
/// Tableau qui est l'objet `arguments` d'une fonction ; objet qui emballe un texte. 
pub const ARGS: u32 = 1 << 15;
/// Objet (`k::OBJ`) qui emballe un texte : ses caractères sont des propriétés calculées.
pub const EMBALLE: u32 = ARGS;
/// Sur une fonction : elle se fait passer pour `undefined` (`document.all`, `[[IsHTMLDDA]]`).
pub const DDA: u32 = ARGS;
/// Sur une cellule `MAP` : c'est un `Set`.
pub const ENSEMBLE: u32 = ARGS;
/// Tableau dont certains éléments ont un accesseur ou des droits à part : ils sont dans la forme, leur
/// case reste vide, et tout passe par le chemin général. (Le bit de `DICO`, qui ne sert qu'aux formes.)
pub const PERCE: u32 = DICO;
/// Fonction dont `name` et `length` sont des propriétés de sa forme (ou ont été effacées). Même bit.
pub const POSEE: u32 = DICO;
/// Mot 5 d'un tableau (percé quand il en porte un) : sa longueur n'est plus modifiable.
pub const LONGUEUR_FIXE: u32 = 1;
/// Mot 5 d'un objet `arguments` dont `length` et `Symbol.iterator` sont devenus des propriétés de sa forme.
pub const LONGUEUR_PROPRE: u32 = 2;
/// Tableau gelé.
pub const FIGE: u32 = 1 << 14;

const JEUNE: u32 = 4096;
const VIEUX_A: u32 = 64 << 20;
const VIEUX_B: u32 = 2 << 30;
const RESERVE: usize = 4 << 30;
/// Les cellules lues au bord de la réserve doivent rester dans une zone à nous.
const GARDE: usize = 64 << 20;
pub const TAILLE_JEUNE: u32 = 1 << 20;

extern "C" {
    fn mmap(a: *mut c_void, n: usize, prot: c_int, fl: c_int, fd: c_int, off: i64) -> *mut c_void;
    fn munmap(a: *mut c_void, n: usize) -> c_int;
    fn madvise(a: *mut c_void, n: usize, c: c_int) -> c_int;
}

pub struct Tas {
    pub base: *mut u8,
    pub haut: u32,
    /// Au-delà, un ramassage est demandé au prochain point sûr.
    pub limite: u32,
    vieux: u32,
    pub vieux_haut: u32,
    seuil: u32,
    retenus: Vec<R>,
    pub epoque: u32,
    pub mineurs: u32,
    /// Taille de la jeune génération avant ramassage ; minuscule pour les tests.
    pub jeune: u32,
    pub majeurs: u32,
    /// Table des textes uniques (adressage ouvert) : VALS.
    pub atomes: R,
    pub n_atomes: u32,
}

impl Tas {
    pub fn new() -> Tas {
        // SAFETY : réserve anonyme privée ; les pages ne sont allouées qu'au premier accès.
        let base = unsafe { mmap(std::ptr::null_mut(), RESERVE + GARDE, 3, 0x2 | 0x20 | 0x4000, -1, 0) } as *mut u8;
        assert!(base as isize != -1, "réserve d'adresses refusée");
        // SAFETY : pages d'un tenant interdites : le tas grossit par petits morceaux.
        unsafe { madvise(base.cast(), RESERVE + GARDE, 15) };
        Tas { base, haut: JEUNE, limite: JEUNE + TAILLE_JEUNE, vieux: VIEUX_A, vieux_haut: VIEUX_A, seuil: 4 << 20, retenus: vec![], epoque: 0, mineurs: 0, jeune: TAILLE_JEUNE, majeurs: 0, atomes: 0, n_atomes: 0 }
    }
    #[inline(always)]
    pub fn p(&self, r: R) -> *mut u32 {
        // SAFETY : tout décalage de 32 bits tombe dans la réserve.
        unsafe { self.base.add(r as usize) as *mut u32 }
    }
    /// Mot `i` de la cellule `r`.
    #[inline(always)]
    pub fn l(&self, r: R, i: usize) -> u32 {
        // SAFETY : `r` et `i` viennent de cellules bien formées ; au pire, on lit dans la réserve ou sa garde.
        unsafe { *self.p(r).add(i) }
    }
    /// Écriture sans barrière : nombres bruts, cellules qui viennent d'être créées, références anciennes.
    #[inline(always)]
    pub fn e(&self, r: R, i: usize, v: u32) {
        unsafe { *self.p(r).add(i) = v }
    }
    /// Écriture d'une valeur, avec barrière de génération.
    #[inline(always)]
    pub fn ev(&mut self, r: R, i: usize, v: V) {
        self.e(r, i, v);
        if Tas::a_retenir(r, v) {
            self.retenir(r)
        }
    }
    /// Cellule ancienne `r` où l'on range une jeune `v`.
    #[inline(always)]
    pub fn a_retenir(r: R, v: V) -> bool {
        r >= VIEUX_A && v < VIEUX_A && est_ref(v)
    }
    #[inline]
    pub fn retenir(&mut self, r: R) {
        let h = self.l(r, 0);
        if r >= VIEUX_A && h & RETENUE == 0 {
            self.e(r, 0, h | RETENUE);
            self.retenus.push(r);
        }
    }
    #[inline(always)]
    pub fn sorte(&self, r: R) -> u8 {
        self.l(r, 0) as u8
    }
    #[inline(always)]
    pub fn est(&self, v: V, s: u8) -> bool {
        est_ref(v) && self.sorte(v) == s
    }
    /// Objet au sens du langage (objet, tableau, fonction, Map).
    #[inline(always)]
    pub fn est_objet(&self, v: V) -> bool {
        est_ref(v) && self.sorte(v) <= k::PROXY
    }
    /// Alloue `mots` mots (en-tête compris) ; contenu à remplir par l'appelant.
    #[inline(always)]
    pub fn neuf(&mut self, s: u8, mots: usize) -> R {
        let t = (mots * 4 + 7) & !7;
        let r = self.haut;
        if t as u64 + r as u64 > (VIEUX_A - 65536) as u64 {
            return self.grand(s, mots);
        }
        self.haut = r + t as u32;
        self.e(r, 0, s as u32 | ((t as u32 / 8).min(0xffff) << 16));
        if mots & 1 != 0 {
            self.e(r, mots, 0);
        }
        r
    }
    /// `neuf` d'une petite cellule, si elle tient dans la jeune génération.
    #[inline(always)]
    pub fn neuf_court(&mut self, s: u8, mots: usize) -> Option<R> {
        let t = (mots as u32 * 4 + 7) & !7;
        let r = self.haut;
        if mots > 0xffff || t + r > VIEUX_A - 65536 {
            return None;
        }
        self.haut = r + t;
        self.e(r, 0, s as u32 | (t / 8) << 16);
        // Bourrage : le dernier mot double est toujours réécrit par l'appelant, sauf sa fin.
        self.e(r, t as usize / 4 - 1, 0);
        Some(r)
    }
    /// Trop grand pour la jeune génération : directement dans l'ancienne, retenu pour le prochain ramassage.
    #[cold]
    fn grand(&mut self, s: u8, mots: usize) -> R {
        let t = (mots * 4 + 7) & !7;
        let r = self.vieux_haut;
        assert!((r - self.vieux) as usize + t < (2 << 30) - (128 << 20), "mémoire JavaScript épuisée");
        self.vieux_haut = r + t as u32;
        self.e(r, 0, s as u32 | ((t as u32 / 8).min(0xffff) << 16));
        for i in 1..(t / 4) {
            self.e(r, i, 0)
        }
        self.retenir(r);
        self.limite = 0;
        r
    }
    /// Mots occupés par la cellule, bourrage compris.
    #[inline]
    fn mots(&self, r: R) -> usize {
        let h = self.l(r, 0);
        let t = (h >> 16) as usize;
        if t != 0xffff {
            return t * 2;
        }
        let n = self.l(r, 1) as usize;
        let m = match h as u8 {
            k::VALS => 2 + n,
            k::T8 => 3 + n.div_ceil(4),
            k::T16 => 3 + n.div_ceil(2),
            k::BRUT => 2 + n.div_ceil(4),
            k::BIG => 3 + n,
            _ => unreachable!("grande cellule"),
        };
        (m + 1) & !1
    }
    /// Intervalle de mots contenant des valeurs.
    #[inline(always)]
    fn champs(&self, r: R, mots: usize) -> (usize, usize) {
        match self.sorte(r) {
            k::OBJ | k::CTX => (1, mots),
            k::TAB => (1, 4),
            k::FON => (1, 8),
            k::PROXY => (1, 5),
            k::MAP | k::VUE => (1, 4),
            k::VALS => (2, 2 + self.l(r, 1) as usize),
            k::CORDE => (2, 4),
            k::SYM => (2, 3),
            k::FORME => (1, 10),
            k::CODE => (1, 11),
            _ => (0, 0),
        }
    }
    #[inline(always)]
    fn deplacer(&mut self, v: V, min: u32, max: u32) -> V {
        if !est_ref(v) || v < min || v >= max {
            return v;
        }
        let h = self.l(v, 0);
        if h as u8 == k::PARTIE {
            return self.l(v, 1);
        }
        let m = self.mots(v);
        let n = self.vieux_haut;
        // SAFETY : deux zones disjointes de la réserve. La plupart des cellules tiennent en quelques mots :
        // les recopier un à un évite un appel à `memcpy` (`volatile` empêche le compilateur de le remettre).
        unsafe {
            if m <= 16 {
                let (de, vers) = (self.p(v) as *const u64, self.p(n) as *mut u64);
                (0..m / 2).for_each(|i| vers.add(i).write_volatile(de.add(i).read()));
            } else {
                std::ptr::copy_nonoverlapping(self.p(v), self.p(n), m)
            }
        };
        self.vieux_haut = n + m as u32 * 4;
        self.e(n, 0, h & !RETENUE);
        self.e(v, 0, k::PARTIE as u32);
        self.e(v, 1, n);
        n
    }
    fn balayer(&mut self, r: R, min: u32, max: u32) -> usize {
        let m = self.mots(r);
        let (a, b) = self.champs(r, m);
        for i in a..b {
            let v = self.l(r, i);
            if est_ref(v) {
                let n = self.deplacer(v, min, max);
                self.e(r, i, n);
            }
        }
        m
    }
    /// Copie les cellules jeunes atteignables dans l'ancienne génération.
    pub fn mineur(&mut self, racines: &mut dyn FnMut(&mut dyn FnMut(&mut V))) {
        self.mineurs += 1;
        self.epoque += 1;
        let mut s = self.vieux_haut;
        let (min, max) = (JEUNE, VIEUX_A);
        racines(&mut |v| *v = self.deplacer(*v, min, max));
        self.atomes = self.deplacer(self.atomes, min, max);
        for r in std::mem::take(&mut self.retenus) {
            let h = self.l(r, 0);
            self.e(r, 0, h & !RETENUE);
            self.balayer(r, min, max);
        }
        while s < self.vieux_haut {
            s += self.balayer(s, min, max) as u32 * 4;
        }
        // Une rafale inhabituelle ne doit pas garder ses pages.
        if self.haut > JEUNE + 2 * TAILLE_JEUNE {
            // SAFETY : zone jeune, dont tout le contenu vivant vient d'être copié.
            unsafe { madvise(self.p(JEUNE + 2 * TAILLE_JEUNE).cast(), (self.haut - JEUNE - 2 * TAILLE_JEUNE) as usize, 4) };
        }
        self.haut = JEUNE;
        self.limite = JEUNE + self.jeune;
    }
    /// Au repos : les pages de la jeune génération, vide après un ramassage, sont rendues. Elles reviennent
    /// au premier objet créé.
    pub fn rendre_jeune(&mut self) {
        if self.haut == JEUNE {
            // SAFETY : zone jeune, sans rien de vivant.
            unsafe { madvise(self.p(JEUNE).cast(), 2 * TAILLE_JEUNE as usize, 4) };
        }
    }
    /// Octets de l'ancienne génération.
    pub fn occupe(&self) -> u32 {
        self.vieux_haut - self.vieux
    }
    pub fn majeur_utile(&self) -> bool {
        self.vieux_haut - self.vieux > self.seuil
    }
    /// Recopie tout ce qui est atteignable dans l'autre moitié et rend l'ancienne au système.
    pub fn majeur(&mut self, racines: &mut dyn FnMut(&mut dyn FnMut(&mut V))) {
        self.mineur(racines);
        self.majeurs += 1;
        let (min, max) = (self.vieux, self.vieux_haut);
        self.vieux = if min == VIEUX_A { VIEUX_B } else { VIEUX_A };
        self.vieux_haut = self.vieux;
        let mut s = self.vieux;
        racines(&mut |v| *v = self.deplacer(*v, min, max));
        while s < self.vieux_haut {
            self.alleger(s);
            s += self.balayer(s, min, max) as u32 * 4;
        }
        // Table des atomes : faible. Seuls les textes encore utilisés y restent.
        let t = self.atomes;
        let cap = self.l(t, 1);
        let mut l = vec![];
        for i in 0..cap as usize {
            let a = self.l(t, 2 + i);
            if est_ref(a) && a != 0 && self.sorte(a) == k::PARTIE {
                l.push(self.l(a, 1));
            }
        }
        let cap = (l.len() * 2).next_power_of_two().max(1024);
        let n = self.vieux_haut;
        self.vieux_haut = n + ((cap as u32 + 2) * 4);
        let t8 = (cap + 2) / 2;
        self.e(n, 0, k::VALS as u32 | ((t8 as u32).min(0xffff) << 16));
        self.e(n, 1, cap as u32);
        (0..cap).for_each(|i| self.e(n, 2 + i, 0));
        self.atomes = n;
        self.n_atomes = l.len() as u32;
        for a in l {
            let mut i = self.l(a, 2) as usize & (cap - 1);
            while self.l(n, 2 + i) != 0 {
                i = (i + 1) & (cap - 1);
            }
            self.e(n, 2 + i, a);
        }
        // SAFETY : moitié quittée ; plus rien n'y renvoie.
        unsafe { madvise(self.p(min).cast(), ((max - min) as usize + 4095) & !4095, 4) };
        self.seuil = ((self.vieux_haut - self.vieux) / 2 * 3).max(4 << 20);
    }
    /// Avant copie d'une forme : ses tables se reconstruisent au besoin.
    fn alleger(&mut self, r: R) {
        if self.sorte(r) == k::FORME && self.l(r, 0) & DICO == 0 {
            self.e(r, 8, 0);
            self.e(r, 9, 0);
        }
    }
    pub fn vivants(&self) -> &[u8] {
        // SAFETY : zone initialisée de l'ancienne génération ; le tas est emprunté.
        unsafe { std::slice::from_raw_parts(self.p(self.vieux).cast(), (self.vieux_haut - self.vieux) as usize) }
    }
    pub fn zone(&self) -> (u32, u32) {
        (self.vieux, self.vieux_haut)
    }
    /// Projette un fichier (copie à l'écriture) à la place de l'ancienne génération : rien n'est lu d'avance.
    pub fn projeter(&mut self, f: &std::fs::File, decalage: u64, debut: u32, haut: u32) -> bool {
        use std::os::fd::AsRawFd;
        if (debut != VIEUX_A && debut != VIEUX_B) || haut < debut || decalage % 4096 != 0 {
            return false;
        }
        let n = (haut - debut) as usize;
        // SAFETY : remplace des pages vides de notre réserve ; projection privée.
        let r = unsafe { mmap(self.p(debut).cast(), n, 3, 0x2 | 0x10, f.as_raw_fd(), decalage as i64) };
        if r as isize == -1 {
            return false;
        }
        self.vieux = debut;
        self.vieux_haut = haut;
        self.seuil = ((haut - debut) / 2 * 3).max(4 << 20);
        true
    }

    /// Même effet que `projeter`, par copie.
    pub fn copier(&mut self, b: &[u8], debut: u32) {
        assert!(debut == VIEUX_A || debut == VIEUX_B);
        // SAFETY : zone vide de notre réserve, assez grande pour toute génération.
        unsafe { std::ptr::copy_nonoverlapping(b.as_ptr(), self.p(debut).cast(), b.len()) };
        self.vieux = debut;
        self.vieux_haut = debut + b.len() as u32;
        self.seuil = (b.len() as u32 / 2 * 3).max(4 << 20);
    }

    // ---- textes ----
    pub fn texte8(&mut self, b: &[u8]) -> R {
        let r = self.neuf(k::T8, 3 + b.len().div_ceil(4));
        self.e(r, 1, b.len() as u32);
        self.e(r, 2, 0);
        if !b.is_empty() {
            self.e(r, 2 + b.len().div_ceil(4), 0);
        }
        // SAFETY : place réservée juste au-dessus.
        unsafe { std::ptr::copy_nonoverlapping(b.as_ptr(), self.p(r).add(3).cast(), b.len()) };
        r
    }
    pub fn texte(&mut self, s: &str) -> R {
        if s.is_ascii() {
            return self.texte8(s.as_bytes());
        }
        self.texte16(&s.encode_utf16().collect::<Vec<_>>())
    }
    pub fn texte16(&mut self, u: &[u16]) -> R {
        if u.iter().all(|&c| c < 256) {
            return self.texte8(&u.iter().map(|&c| c as u8).collect::<Vec<_>>());
        }
        let r = self.neuf(k::T16, 3 + u.len().div_ceil(2));
        self.e(r, 1, u.len() as u32);
        self.e(r, 2, 0);
        self.e(r, 2 + u.len().div_ceil(2), 0);
        // SAFETY : place réservée juste au-dessus.
        unsafe { std::ptr::copy_nonoverlapping(u.as_ptr(), self.p(r).add(3).cast(), u.len()) };
        r
    }
    #[inline(always)]
    pub fn est_texte(&self, v: V) -> bool {
        est_ref(v) && matches!(self.sorte(v), k::T8 | k::T16 | k::CORDE)
    }
    #[inline(always)]
    pub fn oct(&self, r: R) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.p(r).add(3).cast(), self.l(r, 1) as usize) }
    }
    pub fn uni(&self, r: R) -> &[u16] {
        unsafe { std::slice::from_raw_parts(self.p(r).add(3).cast(), self.l(r, 1) as usize) }
    }
    /// Texte à plat (T8 ou T16). Une corde garde le résultat.
    pub fn plat(&mut self, r: R) -> R {
        if self.sorte(r) != k::CORDE {
            return r;
        }
        if self.l(r, 3) == 0 {
            return self.l(r, 2);
        }
        let (mut pile, mut large, mut l) = (vec![r], false, vec![]);
        while let Some(x) = pile.pop() {
            match self.sorte(x) {
                k::CORDE if self.l(x, 3) == 0 => pile.push(self.l(x, 2)),
                k::CORDE => {
                    pile.push(self.l(x, 3));
                    pile.push(self.l(x, 2))
                }
                s => {
                    large |= s == k::T16;
                    l.push(x)
                }
            }
        }
        let n = if large {
            let mut u: Vec<u16> = vec![];
            for x in l {
                if self.sorte(x) == k::T8 { u.extend(self.oct(x).iter().map(|&c| c as u16)) } else { u.extend_from_slice(self.uni(x)) }
            }
            self.texte16(&u)
        } else {
            let mut b: Vec<u8> = Vec::with_capacity(self.l(r, 1) as usize);
            l.iter().for_each(|&x| b.extend_from_slice(self.oct(x)));
            self.texte8(&b)
        };
        self.ev(r, 2, n);
        self.e(r, 3, 0);
        n
    }
    pub fn concat(&mut self, a: R, b: R) -> R {
        let (la, lb) = (self.l(a, 1), self.l(b, 1));
        if la == 0 {
            return b;
        }
        if lb == 0 {
            return a;
        }
        if la + lb < 24 {
            let (a, b) = (self.plat(a), self.plat(b));
            if self.sorte(a) == k::T8 && self.sorte(b) == k::T8 {
                let mut t = [0u8; 24];
                t[..la as usize].copy_from_slice(self.oct(a));
                t[la as usize..(la + lb) as usize].copy_from_slice(self.oct(b));
                return self.texte8(&t[..(la + lb) as usize]);
            }
        }
        let r = self.neuf(k::CORDE, 4);
        self.e(r, 1, la + lb);
        self.e(r, 2, a);
        self.e(r, 3, b);
        r
    }
    /// Empreinte du contenu, jamais nulle, indépendante de l'encodage.
    pub fn empreinte(&mut self, r: R) -> u32 {
        let h = self.l(r, 2);
        if h != 0 {
            return h;
        }
        let mut h = 0x811c_9dc5u32;
        let mut f = |c: u32| h = (h ^ c).wrapping_mul(0x0100_0193);
        if self.sorte(r) == k::T8 { self.oct(r).iter().for_each(|&c| f(c as u32)) } else { self.uni(r).iter().for_each(|&c| f(c as u32)) }
        h = (h ^ (h >> 15)) | 1;
        self.e(r, 2, h);
        h
    }
    pub fn memes(&self, a: R, b: R) -> bool {
        if self.l(a, 1) != self.l(b, 1) {
            return false;
        }
        match (self.sorte(a), self.sorte(b)) {
            (k::T8, k::T8) => self.oct(a) == self.oct(b),
            (k::T16, k::T16) => self.uni(a) == self.uni(b),
            // `texte16` ramène tout ce qui tient sur un octet à T8.
            _ => false,
        }
    }
    /// Version unique d'un texte.
    pub fn atome(&mut self, r: R) -> R {
        let r = self.plat(r);
        if self.l(r, 0) & ATOME != 0 {
            return r;
        }
        let h = self.empreinte(r);
        if self.atomes == 0 {
            self.atomes = self.vals(1024, 0);
        }
        let cap = self.l(self.atomes, 1) as usize;
        let mut i = h as usize & (cap - 1);
        loop {
            let a = self.l(self.atomes, 2 + i);
            if a == 0 {
                break;
            }
            if self.l(a, 2) == h && self.memes(a, r) {
                return a;
            }
            i = (i + 1) & (cap - 1);
        }
        let e = self.l(r, 0);
        self.e(r, 0, e | ATOME);
        self.ev(self.atomes, 2 + i, r);
        self.n_atomes += 1;
        if self.n_atomes as usize * 2 > cap {
            let (v, n) = (self.atomes, self.vals(cap as u32 * 2, 0));
            for j in 0..cap {
                let a = self.l(v, 2 + j);
                if a != 0 {
                    let mut i = self.l(a, 2) as usize & (cap * 2 - 1);
                    while self.l(n, 2 + i) != 0 {
                        i = (i + 1) & (cap * 2 - 1);
                    }
                    self.ev(n, 2 + i, a);
                }
            }
            self.atomes = n;
        }
        r
    }
    pub fn vals(&mut self, cap: u32, v: V) -> R {
        let r = self.neuf(k::VALS, 2 + cap as usize);
        self.e(r, 1, cap);
        for i in 0..cap as usize {
            self.e(r, 2 + i, v);
        }
        r
    }
    /// Copie des octets d'une cellule `BRUT`.
    pub fn octets(&self, r: R) -> Vec<u8> {
        // SAFETY : la cellule tient ces octets après son en-tête de 8.
        unsafe { std::slice::from_raw_parts(self.p(r).add(2).cast(), self.l(r, 1) as usize) }.to_vec()
    }
    pub fn brut(&mut self, b: &[u8]) -> R {
        let r = self.neuf(k::BRUT, 2 + b.len().div_ceil(4));
        self.e(r, 1, b.len() as u32);
        unsafe { std::ptr::copy_nonoverlapping(b.as_ptr(), self.p(r).add(2).cast(), b.len()) };
        r
    }

    // ---- nombres ----
    #[inline(always)]
    pub fn nombre(&mut self, x: f64) -> V {
        let i = x as i32;
        if i as f64 == x && tient(i as i64) && (i != 0 || x.is_sign_positive()) {
            return ent(i);
        }
        self.reel(x)
    }
    pub fn reel(&mut self, x: f64) -> V {
        let r = self.neuf(k::NUM, 4);
        self.e(r, 1, 0);
        unsafe { (self.p(r).add(2) as *mut f64).write(x) };
        r
    }
    #[inline(always)]
    pub fn lire_reel(&self, r: R) -> f64 {
        unsafe { (self.p(r).add(2) as *const f64).read() }
    }
}
impl Default for Tas {
    fn default() -> Self {
        Self::new()
    }
}
impl Drop for Tas {
    fn drop(&mut self) {
        // SAFETY : réserve créée par `new`, plus aucun accès ensuite.
        unsafe { munmap(self.base.cast(), RESERVE + GARDE) };
    }
}
