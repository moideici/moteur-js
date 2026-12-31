//! Chemin rapide de l'interpréteur : une petite fonction par instruction courante, qui finit en sautant
//! à la suivante. L'état (instruction, registres, tas, caches, contexte) voyage dans les registres du
//! processeur au lieu d'être relu en pile, et chaque instruction a son propre saut indirect.
//!
//! Rien n'est décidé ici : une instruction qui sort du cas simple rend la main (`SORTIE`) sans avoir rien
//! modifié, et `Vm::boucle_` la joue en entier. Le sens du langage n'est donc écrit que là-bas.
//!
//! Le saut final est un appel terminal. Rust stable ne le promet pas ; LLVM le fait dès qu'il optimise, que
//! les signatures sont identiques et qu'aucune variable locale n'a vu son adresse partir ailleurs. D'où deux
//! sortes de fonctions : `direct`, qui n'appelle rien et saute à la suivante ; `lent`, qui peut appeler le
//! reste du moteur et repasse par `lancer`. Sans optimisation (`debug_assertions`), toutes y repassent.
//! `tests/moteur.rs` (`pile_constante`) vérifie que la pile ne grandit pas.
use super::*;

/// Machine, instruction suivante, registres du cadre, base du tas, caches (bas) et contexte (haut), instruction.
type F = unsafe extern "C" fn(*mut Vm, *const u64, *mut u32, *mut u8, u64, u64) -> u32;

/// L'instruction en `Vm::sortie` reste à jouer par la boucle ordinaire.
pub const SORTIE: u32 = 0;
/// Une exception est levée.
pub const LEVE: u32 = 1;
/// Continuer avec l'état rangé en `Vm::etat`.
const SUITE: u32 = 2;
/// Dernier cadre rendu : la valeur est en `Vm::sortie`.
pub const FINI: u32 = 3;

/// Exécute à partir de `pc` jusqu'à une instruction que le chemin rapide ne finit pas. Le cadre courant
/// peut avoir changé au retour ; `m.sortie` donne l'instruction et le contexte où reprendre.
#[inline(always)]
pub fn lancer(m: &mut Vm, pc: *const u64, r: *mut u32, ca: R, ctx: V, fond: usize) -> u32 {
    m.fond = fond;
    let b = m.t.base;
    let e = ca as u64 | (ctx as u64) << 32;
    // SAFETY : état du cadre courant, tenu à jour par `boucle_`.
    unsafe {
        let i = *pc;
        let mut x = TABLE[i as u8 as usize](m, pc.add(1), r, b, e, i);
        while x == SUITE {
            let (pc, r, e) = m.etat;
            let i = *pc;
            x = TABLE[i as u8 as usize](m, pc.add(1), r, b, e, i);
        }
        x
    }
}

#[inline(always)]
unsafe fn l(b: *mut u8, r: R, i: usize) -> u32 {
    *(b.add(r as usize) as *mut u32).add(i)
}
#[inline(always)]
unsafe fn e_(b: *mut u8, r: R, i: usize, v: u32) {
    *(b.add(r as usize) as *mut u32).add(i) = v
}
#[inline(always)]
unsafe fn sorte(b: *mut u8, r: R) -> u8 {
    *b.add(r as usize)
}
#[inline(always)]
unsafe fn est(b: *mut u8, v: V, s: u8) -> bool {
    est_ref(v) && sorte(b, v) == s
}
/// Écriture de `v` dans `o` sans passer par la liste des cellules retenues.
#[inline(always)]
unsafe fn sans_barriere(b: *mut u8, o: R, v: V) -> bool {
    !Tas::a_retenir(o, v) || l(b, o, 0) & RETENUE != 0
}
#[inline(always)]
unsafe fn sommet(m: *mut Vm) -> *mut Cadre {
    let c = &mut (*m).cadres;
    c.as_mut_ptr().add(c.len() - 1)
}
#[inline(always)]
unsafe fn racine(m: *mut Vm, i: usize) -> V {
    let v = &(*m).rac;
    *v.as_ptr().add(i)
}
#[inline(always)]
unsafe fn reel(b: *mut u8, v: V) -> Option<f64> {
    if est_ent(v) {
        Some(val_ent(v) as f64)
    } else if est(b, v, k::NUM) {
        Some((b.add(v as usize + 8) as *const f64).read())
    } else {
        None
    }
}

/// Rend la main avant l'instruction en cours.
unsafe extern "C" fn sortir(m: *mut Vm, pc: *const u64, _: *mut u32, _: *mut u8, e: u64, _: u64) -> u32 {
    (*m).sortie = (pc.sub(1), (e >> 32) as u32);
    SORTIE
}

macro_rules! lente {
    (direct) => { false };
    (lent) => { true };
}
/// Déclare des fonctions d'instruction, `direct` ou `lent` (voir en tête). `a`, `bb`, `c` : opérandes ; `suite!()` : instruction suivante ;
/// `lent!()` : laisser celle-ci à la boucle ordinaire, `lent!(f)` : à la fonction `f`.
macro_rules! ops {
    ($d:tt $m:ident $pc:ident $r:ident $b:ident $e:ident $i:ident $a:ident $bb:ident $c:ident ; $($(#[$at:meta])* $sorte:ident $nom:ident $(<$($g:ident : $t:ty),*>)? $corps:block)*) => {$(
        $(#[$at])*
        #[allow(unused_variables, unused_mut, unused_macros, unreachable_code)]
        unsafe extern "C" fn $nom $(<$(const $g: $t),*>)? ($m: *mut Vm, mut $pc: *const u64, mut $r: *mut u32, $b: *mut u8, mut $e: u64, $i: u64) -> u32 {
            let ($a, $bb, $c) = (($i >> 16) as u16 as usize, ($i >> 32) as u16 as usize, ($i >> 48) as usize);
            macro_rules! suite {
                () => {{
                    if cfg!(debug_assertions) || lente!($sorte) {
                        (*$m).etat = ($pc, $r, $e);
                        return SUITE;
                    }
                    let i = *$pc;
                    return TABLE[i as u8 as usize]($m, $pc.add(1), $r, $b, $e, i);
                }};
            }
            macro_rules! lent {
                () => { return sortir($m, $pc, $r, $b, $e, $i) };
                ($d f:expr) => { return $d f($m, $pc, $r, $b, $e, $i) };
            }
            macro_rules! g {
                ($d x:expr) => { *$r.add($d x) };
            }
            macro_rules! s {
                ($d x:expr, $d v:expr) => {{ let v = $d v; *$r.add($d x) = v }};
            }
            macro_rules! ctx {
                () => { ($e >> 32) as u32 };
            }
            // Saut relatif ; en arrière, seulement si aucun ramassage ni contrôle de durée n'est dû.
            macro_rules! saut {
                ($d d:expr) => {{
                    let d = $d d as isize;
                    if d < 0 {
                        if (*$m).t.haut > (*$m).t.limite || (*$m).carburant <= 1 {
                            lent!()
                        }
                        (*$m).carburant -= 1;
                    }
                    $pc = $pc.offset(d);
                }};
            }
            // État relu après un appel qui a pu changer de cadre ou déplacer les cellules.
            macro_rules! charger {
                () => {{
                    let c = &*sommet($m);
                    $r = (*$m).pile.add(c.base as usize);
                    $pc = ($b.add(l($b, c.code, 1) as usize + 8) as *const u64).add(c.pc as usize);
                    $e = l($b, c.code, 3) as u64 | (c.ctx as u64) << 32;
                }};
            }
            macro_rules! ranger {
                () => {{
                    let c = &mut *sommet($m);
                    c.pc = $pc.offset_from($b.add(l($b, c.code, 1) as usize + 8) as *const u64) as u32;
                    c.ctx = ctx!();
                }};
            }
            // Joue l'accesseur ou le piège décrit par `acces` ; son résultat ira dans le registre `dst`.
            macro_rules! jouer {
                ($d dst:expr) => {{
                    let dst = $d dst as u16;
                    ranger!();
                    match (*$m).jouer_acces(dst) {
                        Err(()) => return LEVE,
                        Ok(v) => {
                            charger!();
                            if let (Some(v), true) = (v, dst != u16::MAX) { s!(dst as usize, v) }
                        }
                    }
                    suite!()
                }};
            }
            // Résultat d'une fonction lente : exception, accesseur à jouer, ou valeur.
            macro_rules! ou {
                ($d x:expr) => {
                    match $d x { Err(()) => return LEVE, Ok(v) => v }
                };
                ($d x:expr, $d dst:expr) => {{
                    let v = ou!($d x);
                    if v == MARQUE { jouer!($d dst) }
                    v
                }};
            }
            $corps
            suite!()
        }
    )*};
}

/// Comparaison dont le résultat se lit sans déréférencer plus que les en-têtes.
#[inline(always)]
unsafe fn strict(b: *mut u8, x: V, y: V) -> Option<bool> {
    if x == y {
        return if est_ref(x) && sorte(b, x) == k::NUM { None } else { Some(true) };
    }
    if est_ref(x) && est_ref(y) {
        let (h, j) = (l(b, x, 0), l(b, y, 0));
        return if h as u8 <= k::PROXY || j as u8 <= k::PROXY || h & j & ATOME != 0 { Some(false) } else { None };
    }
    if x == ent(0) || y == ent(0) { None } else { Some(false) }
}
#[inline(always)]
unsafe fn dda(b: *mut u8, v: V) -> bool {
    est_ref(v) && v != 0 && sorte(b, v) == k::FON && l(b, v, 0) & DDA != 0
}
#[inline(always)]
unsafe fn vrai(b: *mut u8, v: V) -> Option<bool> {
    if !est_ref(v) {
        return Some(v == VRAI || v & 1 != 0 && v != ent(0));
    }
    match sorte(b, v) {
        k::NUM => None,
        k::FON => Some(l(b, v, 0) & DDA == 0),
        k::T8 | k::T16 | k::CORDE | k::BIG => Some(l(b, v, 1) != 0),
        _ => Some(true),
    }
}
#[inline(always)]
unsafe fn laxiste(b: *mut u8, x: V, y: V) -> Option<bool> {
    let rien = |v: V| v & !8 == INDEF;
    if rien(x) || rien(y) {
        return Some(rien(x) && (rien(y) || dda(b, y)) || rien(y) && dda(b, x));
    }
    if x & y & 1 != 0 {
        return Some(x == y);
    }
    if est_ref(x) && est_ref(y) && l(b, x, 0) & l(b, y, 0) & ATOME != 0 { Some(x == y) } else { None }
}
/// Rang dans `TYPES`, sauf pour un mandataire.
#[inline(always)]
unsafe fn type_de(b: *mut u8, v: V) -> Option<usize> {
    const T: [u8; 32] = {
        let mut t = [1; 32];
        t[k::T8 as usize] = 4;
        t[k::T16 as usize] = 4;
        t[k::CORDE as usize] = 4;
        t[k::NUM as usize] = 3;
        t[k::SYM as usize] = 5;
        t[k::FON as usize] = 6;
        t[k::PROXY as usize] = 8;
        t[k::BIG as usize] = 7;
        t
    };
    if est_ent(v) {
        return Some(3);
    }
    if !est_ref(v) || v == 0 {
        return Some(match v {
            INDEF | TROU => 0,
            NUL => 1,
            VRAI | FAUX => 2,
            _ => return None,
        });
    }
    let t = T[sorte(b, v) as usize & 31] as usize;
    if t == 6 && dda(b, v) {
        return Some(0);
    }
    if t == 8 { None } else { Some(t) }
}

#[inline(always)]
fn rang_aiguille(ou: u32, x: V) -> usize {
    ((ou >> 3) ^ (x >> 1) ^ (x >> 3)) as usize & (COMMUN - 1)
}

// Comparaisons d'ordre et opérations entières, choisies à la compilation.
const LT: u8 = 0;
const LE: u8 = 1;
const GT: u8 = 2;
const GE: u8 = 3;
#[inline(always)]
fn ordre<T: PartialOrd>(o: u8, x: T, y: T) -> bool {
    match o {
        LT => x < y,
        LE => x <= y,
        GT => x > y,
        _ => x >= y,
    }
}
const ET: u8 = 0;
const OU: u8 = 1;
const OUX: u8 = 2;
const GAUCHE: u8 = 3;
const DROITE: u8 = 4;

ops! {$ m pc r b e i a bb c;
    direct constante {
        let code = (*sommet(m)).code;
        s!(a, l(b, l(b, code, 2), 2 + (i >> 32) as usize))
    }
    direct imm { s!(a, (i >> 32) as u32) }
    direct copie { s!(a, g!(bb)) }
    direct copie2 {
        s!(a, g!(bb));
        s!(a + 1, g!(c))
    }
    direct lit_obj {
        let (de, n) = plage(bb);
        let f = l(b, e as u32, 2 + c * CACHE + 1);
        if f == 0 { lent!() }
        let Some(x) = (*m).t.neuf_court(k::OBJ, 3 + n) else { lent!() };
        e_(b, x, 1, f);
        e_(b, x, 2, 0);
        for j in 0..n { e_(b, x, 3 + j, g!(de + j)) }
        s!(a, x)
    }
    direct lit_tab {
        let (de, n) = plage(bb);
        let Some(t) = (*m).t.neuf_court(k::VALS, 2 + n) else { lent!() };
        e_(b, t, 1, n as u32);
        for j in 0..n { e_(b, t, 2 + j, g!(de + j)) }
        let Some(x) = (*m).t.neuf_court(k::TAB, 6) else { lent!() };
        for (j, v) in [racine(m, rac::F_TAB), 0, t, n as u32, 0].into_iter().enumerate() { e_(b, x, 1 + j, v) }
        s!(a, x)
    }
    direct lire_global {
        let v = l(b, racine(m, rac::GLOB), 2 + (i >> 32) as usize);
        if v == TROU { lent!() }
        s!(a, v)
    }
    direct lire_ctx<V: bool> {
        let mut x = ctx!();
        for _ in 0..bb { x = l(b, x, 1) }
        let v = l(b, x, 2 + c);
        if V && v == TROU { lent!() }
        s!(a, v)
    }
    direct ecrire_ctx {
        let mut x = ctx!();
        for _ in 0..bb { x = l(b, x, 1) }
        let v = g!(a);
        if !sans_barriere(b, x, v) { lent!() }
        e_(b, x, 2 + c, v)
    }
    direct ouvrir_ctx {
        let n = (i >> 32) as usize;
        let Some(x) = (*m).t.neuf_court(k::CTX, 2 + n) else { lent!() };
        e_(b, x, 1, ctx!());
        for j in 0..n { e_(b, x, 2 + j, INDEF) }
        e = e as u32 as u64 | (x as u64) << 32
    }
    direct fermer_ctx {
        let mut x = ctx!();
        for _ in 0..a { x = l(b, x, 1) }
        e = e as u32 as u64 | (x as u64) << 32
    }
    direct neuf_obj {
        let f = racine(m, rac::FORMES + bb);
        let n = val_ent(l(b, f, 6)) as u32 as usize;
        let Some(x) = (*m).t.neuf_court(k::OBJ, 3 + n) else { lent!() };
        e_(b, x, 1, f);
        e_(b, x, 2, 0);
        for j in 0..n { e_(b, x, 3 + j, INDEF) }
        s!(a, x)
    }
    lent neuf_tab { s!(a, (*m).tableau((i >> 32) as u32)) }
    direct pousser {
        let (t, v) = (g!(a), g!(bb));
        let (n, x) = (l(b, t, 4), l(b, t, 3));
        if x == 0 || n >= l(b, x, 1) || !sans_barriere(b, x, v) { lent!(pousser_lent) }
        e_(b, x, 2 + n as usize, v);
        e_(b, t, 4, n + 1)
    }
    #[cold] lent pousser_lent { (*m).pousser(g!(a), g!(bb)) }
    direct fermeture {
        let h = &*sommet(m);
        let k = l(b, l(b, h.code, 2), 2 + (i >> 32) as usize);
        if val_ent(l(b, k, 5)) as u32 & (F_GEN | F_ASYNC) != 0 { lent!() }
        let origine = if val_ent(l(b, k, 5)) as u32 & F_FLECHE != 0 { l(b, h.fon, 7) } else { 0 };
        let Some(f) = (*m).t.neuf_court(k::FON, 8) else { lent!() };
        for (j, v) in [racine(m, rac::F_FON), 0, k, ctx!(), g!(0), 0, origine].into_iter().enumerate() {
            e_(b, f, 1 + j, v)
        }
        s!(a, f)
    }
    direct lire {
        let o = g!(bb);
        if !est_ref(o) || sorte(b, o) > k::PROXY { lent!(lire_lent) }
        // Entrée du cache : [clé, (forme, case, porteur) deux fois, époque].
        let f = l(b, o, 1);
        let m0 = (b.add(e as u32 as usize) as *const u32).add(2 + c * CACHE);
        let mut d = m0.add(1);
        if *d != f {
            d = m0.add(4);
            if *d != f { lent!(lire_commun) }
        }
        let w = *d.add(1) >> 1;
        if w & (HERITE | MUTEUR) == 0 {
            let p = if w & LIGNE != 0 { o } else { l(b, o, 2) };
            s!(a, l(b, p, (w & CASE) as usize));
            suite!()
        }
        if w & MUTEUR != 0 || *m0.add(7) >> 1 != (*m).epoque_proto & 0x3fff_ffff { lent!(lire_lent) }
        let mut p = *d.add(2);
        if p != INDEF {
            if w & LIGNE == 0 { p = l(b, p, 2) }
            p = l(b, p, (w & CASE) as usize);
        }
        s!(a, p)
    }
    /// Lecture qui voit passer plus de deux formes : cache partagé entre toutes les lectures.
    direct lire_commun {
        let o = g!(bb);
        let (f, cle) = (l(b, o, 1), l(b, e as u32, 2 + c * CACHE));
        let t = &*(*m).commun.as_ptr().add(rang_commun(f, cle));
        let w = t[2];
        if t[0] != f || t[1] != cle || w & MUTEUR != 0 { lent!(lire_lent) }
        let mut p = o;
        if w & HERITE != 0 {
            if t[4] != (*m).epoque_proto { lent!(lire_lent) }
            p = t[3];
            if p == INDEF {
                s!(a, INDEF);
                suite!()
            }
        }
        if w & LIGNE == 0 { p = l(b, p, 2) }
        s!(a, l(b, p, (w & CASE) as usize))
    }
    #[inline(never)] lent lire_lent {
        let o = g!(bb);
        // Accesseur mémorisé, porté par l'objet ou par un prototype.
        if est_ref(o) && sorte(b, o) <= k::PROXY {
            let (f, m0) = (l(b, o, 1), 2 + c * CACHE);
            for d in [1, 4] {
                let w = l(b, e as u32, m0 + d + 1) >> 1;
                if l(b, e as u32, m0 + d) == f && w & MUTEUR != 0 && l(b, e as u32, m0 + 7) >> 1 == (*m).epoque_proto & 0x3fff_ffff {
                    let p = if w & HERITE == 0 { o } else { l(b, e as u32, m0 + d + 2) };
                    let p = if w & LIGNE != 0 { p } else { l(b, p, 2) };
                    let f = l(b, l(b, p, (w & CASE) as usize), 2);
                    if f == INDEF { lent!() }
                    (*m).acces = (f, o, [0; 4], 0);
                    jouer!(a)
                }
            }
        }
        let v = ou!((*m).lire_lent(o, e as u32, c), a);
        s!(a, v)
    }
    direct ecrire<D: bool> {
        let (o, v) = (g!(a), g!(bb));
        if !est_ref(o) { lent!() }
        let h = l(b, o, 0);
        if h as u8 != k::OBJ { lent!(ecrire_lent::<D>) }
        let f = l(b, o, 1);
        let m0 = (b.add(e as u32 as usize) as *const u32).add(2 + c * CACHE);
        let mut d = m0.add(1);
        if *d != f {
            d = m0.add(4);
            if *d != f { lent!(ecrire_lent::<D>) }
        }
        let w = *d.add(1) >> 1;
        if w & (LIGNE | AJOUT) == LIGNE {
            e_(b, o, (w & CASE) as usize, v);
            if !sans_barriere(b, o, v) { lent!(retenir) }
            suite!()
        }
        if w & AJOUT == 0 {
            let p = l(b, o, 2);
            if !sans_barriere(b, p, v) { lent!() }
            e_(b, p, (w & CASE) as usize, v);
            suite!()
        }
        let f = *d.add(2);
        if w & LIGNE == 0 || h & (PROTO | INEXT) != 0 || *m0.add(7) >> 1 != (*m).epoque_proto & 0x3fff_ffff { lent!(ecrire_lent::<D>) }
        e_(b, o, 1, f);
        e_(b, o, (w & CASE) as usize, v);
        if !sans_barriere(b, o, v) || !sans_barriere(b, o, f) { lent!(retenir) }
    }
    /// L'écriture est faite : l'objet ancien r[a] désigne maintenant une cellule jeune.
    #[cold] lent retenir { (*m).t.retenir(g!(a)) }
    #[inline(never)] lent ecrire_lent<D: bool> {
        let x = (*m).ecrire_lent(g!(a), g!(bb), e as u32, c, D);
        ou!((*m).tolerer(x), u16::MAX);
    }
    direct longueur {
        let o = g!(bb);
        if !est_ref(o) { lent!() }
        let n = match sorte(b, o) {
            k::TAB if l(b, o, 0) & PERCE == 0 || l(b, o, 5) & LONGUEUR_PROPRE == 0 => 4,
            k::T8 | k::T16 | k::CORDE => 1,
            _ => lent!(),
        };
        let v = l(b, o, n);
        if v >= 1 << 30 { lent!() }
        s!(a, ent(v as i32))
    }
    direct lire_el {
        let (o, x) = (g!(bb), g!(c));
        if !est_ref(o) { lent!(lire_el_lent) }
        if est_ent(x) && sorte(b, o) == k::TAB {
            let (n, t) = (val_ent(x) as u32, l(b, o, 3));
            if n >= l(b, o, 4) || n >= l(b, t, 1) { lent!(lire_el_lent) }
            let v = l(b, t, 2 + n as usize);
            if v == TROU { lent!(lire_el_lent) }
            s!(a, v);
            suite!()
        }
        if !est_ref(x) || l(b, x, 0) & ATOME == 0 || sorte(b, o) != k::OBJ { lent!(lire_el_lent) }
        let f = l(b, o, 1);
        let t = *(*m).mega.as_ptr().add(((f >> 3) ^ (x >> 3).wrapping_mul(31)) as usize & 1023);
        if t.0 != f || t.1 != x || t.2 & ACCES != 0 { lent!(lire_el_lent) }
        let (p, n) = (t.2 & CASE, val_ent(l(b, f, 6)) as u32);
        s!(a, if p < n { l(b, o, 3 + p as usize) } else { l(b, l(b, o, 2), 2 + (p - n) as usize) })
    }
    #[inline(never)] lent lire_el_lent {
        let (o, x) = (g!(bb), g!(c));
        let v = ou!((*m).lire_el(o, x), a);
        s!(a, v)
    }
    direct ecrire_el {
        let (o, x, v) = (g!(a), g!(bb), g!(c));
        if !est_ent(x) || !est_ref(o) || l(b, o, 0) & (0xff | FIGE | PERCE | INEXT) != k::TAB as u32 { lent!(ecrire_el_lent) }
        let (n, t) = (val_ent(x) as u32, l(b, o, 3));
        if t == 0 || n >= l(b, t, 1) || n > l(b, o, 4) || (n == l(b, o, 4) && l(b, o, 0) & ARGS != 0) || !sans_barriere(b, t, v) { lent!(ecrire_el_lent) }
        e_(b, t, 2 + n as usize, v);
        if n == l(b, o, 4) { e_(b, o, 4, n + 1) }
    }
    #[inline(never)] lent ecrire_el_lent {
        let (o, x, v) = (g!(a), g!(bb), g!(c));
        if !est_ref(o) { lent!() }
        let m = &mut *m;
        if est_ent(x) && val_ent(x) >= 0 && l(b, o, 0) & (0xff | FIGE | PERCE | INEXT | ARGS) == k::TAB as u32 {
            ou!(m.mettre_el_loin(o, val_ent(x) as u32, v));
            suite!()
        }
        if est_ent(x) && sorte(b, o) == k::VUE && l(b, o, 6) != crate::vues::DATAVIEW && !crate::vues::immuable(m, o) {
            ou!(crate::vues::ecrire_el(m, o, val_ent(x) as f64, v));
            suite!()
        }
        let x = ou!(m.cle(x));
        // Donnée ordinaire déjà présente.
        if l(b, o, 0) & (0xff | PROTO | GLOBAL) == k::OBJ as u32 {
            let f = l(b, o, 1);
            if let Some(p) = m.case(f, x).filter(|p| p & !CASE == 0) {
                let n = m.lignes(f);
                m.ecrire_case(o, n, p, v);
                suite!()
            }
        }
        let r = m.ecrire_(o, x, v, o);
        ou!(m.tolerer(r), u16::MAX);
    }
    direct appel<NU: bool> {
        let f = g!(bb);
        if !est(b, f, k::FON) || (*m).t.haut > (*m).t.limite { lent!() }
        let code = l(b, f, 3);
        if est_ent(code) { lent!(appel_natif::<NU>) }
        let (rp, dr) = (val_ent(l(b, code, 4)) as u32, val_ent(l(b, code, 5)) as u32);
        let (regs, params) = ((rp & 0xffff) as usize, (rp >> 16 & 0xff) as usize);
        let q = r.add(bb + 1);
        if NU { *q = INDEF }
        // Premier appel : le chemin lent l'éveille.
        if dr & F_DORT != 0 { lent!() }
        if dr & (F_FLECHE | F_LAXE | F_CLASSE) != 0 {
            if dr & F_FLECHE != 0 {
                *q = l(b, f, 5)
            } else if dr & F_CLASSE != 0 {
                lent!()
            } else if *q & !8 == INDEF {
                *q = racine(m, rac::GLOBJ)
            } else if !est_ref(*q) || sorte(b, *q) > k::PROXY {
                lent!()
            }
        }
        let v = &mut (*m).cadres;
        let n = v.len();
        let base = q.offset_from((*m).pile) as usize;
        let fin = base + regs.max(c + 1);
        if fin > PILE || n > 20000 || n == v.capacity() { lent!() }
        let de = if c > params && dr & (F_ARGUMENTS | F_RESTE) == 0 { params } else { c };
        // Deux registres à la fois : ces cadres sont petits, un appel à `memset` coûterait davantage.
        let (mut j, vides) = (de + 1, fin - base);
        while j + 1 < vides {
            (q.add(j) as *mut u64).write_unaligned(INDEF as u64 | (INDEF as u64) << 32);
            j += 2;
        }
        if j < vides { *q.add(j) = INDEF }
        let h = v.as_mut_ptr().add(n - 1);
        let debut = b.add(l(b, (*h).code, 1) as usize + 8) as *const u64;
        (*h).pc = pc.offset_from(debut) as u32;
        (*h).ctx = ctx!();
        let ctx = l(b, f, 4);
        let haut = (*h).haut.max(fin as u32);
        h.add(1).write(Cadre { code, fon: f, ctx, pc: 0, base: base as u32, haut, argc: c as u32, dst: a as u16, nt: 0, gen: 0, genre: Genre::Js });
        v.set_len(n + 1);
        r = q;
        pc = b.add(l(b, code, 1) as usize + 8) as *const u64;
        e = l(b, code, 3) as u64 | (ctx as u64) << 32
    }
    #[inline(never)] lent appel_natif<NU: bool> {
        if NU { s!(bb + 1, INDEF) }
        ranger!();
        let bas = (*sommet(m)).base + bb as u32;
        let id = val_ent(l(b, g!(bb), 3)) as u32;
        match (*m).natif(bas, c as u32, a as u16, id, 0) {
            Err(()) => return LEVE,
            Ok(v) => {
                charger!();
                if let Some(v) = v { s!(a, v) }
            }
        }
    }
    direct rendre<I: bool> {
        let v = if I { INDEF } else { g!(a) };
        let l_ = &mut (*m).cadres;
        let n = l_.len() - 1;
        let h = l_.as_mut_ptr().add(n);
        let p = h.sub(1);
        if n == (*m).fond || (*h).nt != 0 || (*p).genre != Genre::Js { lent!(rendre_lent::<I>) }
        // Un `return` peut sortir de `try` encore ouverts.
        let t = &mut (*m).essais;
        while t.last().is_some_and(|x| x.cadre as usize > n) { t.set_len(t.len() - 1) }
        l_.set_len(n);
        r = (*m).pile.add((*p).base as usize);
        pc = (b.add(l(b, (*p).code, 1) as usize + 8) as *const u64).add((*p).pc as usize);
        e = l(b, (*p).code, 3) as u64 | ((*p).ctx as u64) << 32;
        let d = (*h).dst;
        if d != u16::MAX { s!(d as usize, v) }
    }
    /// Retour vers Rust, ou vers une itération native (`map`, `forEach`…).
    #[inline(never)] lent rendre_lent<I: bool> {
        let m = &mut *m;
        // Constructeur : la boucle ordinaire choisit l'objet rendu.
        if m.cadres.last().unwrap().nt != 0 { lent!() }
        let mut v = if I { INDEF } else { g!(a) };
        let mut dst = m.cadres.pop().unwrap().dst;
        let n = m.cadres.len();
        while m.essais.pop_if(|x| x.cadre as usize > n).is_some() {}
        loop {
            if m.cadres.len() == m.fond {
                m.sortie = (std::ptr::null(), v);
                return FINI;
            }
            let h = *m.cadres.last().unwrap();
            if h.genre == Genre::Js { break }
            match ou!(m.avancer(Some(v))) {
                Some(x) => {
                    (v, dst) = (x, h.dst);
                    m.cadres.pop();
                }
                None => {
                    dst = u16::MAX;
                    break;
                }
            }
        }
        charger!();
        if dst != u16::MAX { s!(dst as usize, v) }
    }
    direct essayer {
        let t = &mut (*m).essais;
        if t.len() == t.capacity() { lent!() }
        let h = &*sommet(m);
        let p = pc.offset_from(b.add(l(b, h.code, 1) as usize + 8) as *const u64) as i64 + (i >> 32) as u32 as i32 as i64;
        let n = t.len();
        t.as_mut_ptr().add(n).write(Essai { cadre: (*m).cadres.len() as u32, pc: p as u32, ctx: ctx!() });
        t.set_len(n + 1)
    }
    direct fin_essai {
        let t = &mut (*m).essais;
        t.set_len(t.len() - a)
    }
    #[inline(never)] lent arguments<R: bool> {
        let v = (*m).arguments(a, if R { bb as u32 } else { 0 }, R, !R && c != 0);
        s!(a, v)
    }
    #[inline(never)] lent dans {
        let (x, o) = (g!(bb), g!(c));
        if !est_ref(o) || sorte(b, o) > k::PROXY { lent!() }
        s!(a, bool_v(ou!(objets::dans(&mut *m, o, x))))
    }
    #[inline(never)] lent cles_debut {
        let o = g!(bb);
        let t = ou!(natif::cles_heritees(&mut *m, o));
        s!(a, t);
        s!(a + 1, ent(0));
        s!(a + 2, o);
        s!(a + 3, if est_ref(o) && sorte(b, o) <= k::PROXY { l(b, o, 1) } else { 0 })
    }
    direct add {
        let (x, y) = (g!(bb), g!(c));
        if x & y & 1 == 0 { lent!(add_lent) }
        let z = val_ent(x) as i64 + val_ent(y) as i64;
        if !tient(z) { lent!() }
        s!(a, ent(z as i32))
    }
    #[inline(never)] lent add_lent {
        let v = match (*m).ajouter(g!(bb), g!(c)) { Ok(v) => v, Err(()) => return LEVE };
        s!(a, v)
    }
    direct add_i {
        let z = val_ent(g!(bb)) as i64 + c as u16 as i16 as i64;
        if !est_ent(g!(bb)) || !tient(z) { lent!(reels) }
        s!(a, ent(z as i32))
    }
    direct sous {
        let (x, y) = (g!(bb), g!(c));
        let z = val_ent(x) as i64 - val_ent(y) as i64;
        if x & y & 1 == 0 || !tient(z) { lent!(reels) }
        s!(a, ent(z as i32))
    }
    direct mult {
        let (x, y) = (g!(bb), g!(c));
        let z = val_ent(x) as i64 * val_ent(y) as i64;
        if x & y & 1 == 0 || z == 0 || !tient(z) { lent!(reels) }
        s!(a, ent(z as i32))
    }
    direct modulo {
        let (x, y) = (g!(bb), g!(c));
        if x & y & 1 == 0 || val_ent(x) < 0 || val_ent(y) <= 0 { lent!() }
        s!(a, ent(val_ent(x) % val_ent(y)))
    }
    /// Arithmétique sur deux nombres quelconques.
    #[inline(never)] direct reels {
        let op = i as u16;
        let Some(x) = reel(b, g!(bb)) else { lent!() };
        let y = if op == Op::AddI as u16 || op == Op::Inc as u16 { c as u16 as i16 as f64 } else { let Some(y) = reel(b, g!(c)) else { lent!() }; y };
        let z = if op == Op::Sous as u16 { x - y } else if op == Op::Mult as u16 { x * y } else if op == Op::Div as u16 { x / y } else { x + y };
        s!(a, (*m).t.nombre(z))
    }
    direct bits<O: u8> {
        let (x, y) = (g!(bb), g!(c));
        if x & y & 1 == 0 { lent!(bits_lent::<O>) }
        let (x, y) = (val_ent(x), val_ent(y));
        let z = match O { ET => x & y, OU => x | y, OUX => x ^ y, GAUCHE => x.wrapping_shl(y as u32 & 31), _ => x >> (y & 31) };
        if O == GAUCHE && !tient(z as i64) { lent!(bits_lent::<O>) }
        s!(a, ent(z))
    }
    #[inline(never)] direct bits_lent<O: u8> {
        let (Some(x), Some(y)) = (reel(b, g!(bb)), reel(b, g!(c))) else { lent!() };
        let (x, y) = (Vm::i32_de(x), Vm::i32_de(y));
        let z = match O { ET => x & y, OU => x | y, OUX => x ^ y, GAUCHE => x.wrapping_shl(y as u32 & 31), _ => x >> (y & 31) };
        s!(a, (*m).t.nombre(z as f64))
    }
    direct droite_ns {
        let (Some(x), Some(y)) = (reel(b, g!(bb)), reel(b, g!(c))) else { lent!() };
        s!(a, (*m).t.nombre((Vm::i32_de(x) as u32 >> (Vm::i32_de(y) & 31)) as f64))
    }
    direct et_k {
        let x = g!(bb);
        if !est_ent(x) { lent!() }
        s!(a, ent(val_ent(x) & c as u16 as i16 as i32))
    }
    direct numerique {
        if !est_ent(g!(bb)) { lent!() }
        s!(a, g!(bb))
    }
    direct num {
        if !est_ent(g!(bb)) { lent!(num_lent) }
        s!(a, g!(bb))
    }
    #[inline(never)] lent num_lent {
        let x = ou!((*m).num(g!(bb)));
        s!(a, (*m).t.nombre(x))
    }
    direct compare<O: u8> {
        let (x, y) = (g!(bb), g!(c));
        let v = if x & y & 1 != 0 { ordre(O, x as i32, y as i32) } else {
            let (Some(x), Some(y)) = (reel(b, x), reel(b, y)) else { lent!() };
            ordre(O, x, y)
        };
        s!(a, bool_v(v))
    }
    direct saut_compare<O: u8, OUI: bool> {
        let (x, y) = (g!(a), g!(bb));
        let v = if x & y & 1 != 0 { ordre(O, x as i32, y as i32) } else {
            let (Some(x), Some(y)) = (reel(b, x), reel(b, y)) else { lent!() };
            ordre(O, x, y)
        };
        if v == OUI { saut!(c as i16) }
    }
    direct egal<OUI: bool> {
        let Some(v) = laxiste(b, g!(bb), g!(c)) else { lent!() };
        s!(a, bool_v(v == OUI))
    }
    direct saut_egal<OUI: bool> {
        let Some(v) = laxiste(b, g!(a), g!(bb)) else { lent!() };
        if v == OUI { saut!(c as i16) }
    }
    direct identique<OUI: bool> {
        let Some(v) = strict(b, g!(bb), g!(c)) else { lent!(identique_lent::<OUI>) };
        s!(a, bool_v(v == OUI))
    }
    #[inline(never)] lent identique_lent<OUI: bool> { s!(a, bool_v((*m).strict(g!(bb), g!(c)) == OUI)) }
    direct saut_identique<OUI: bool> {
        let Some(v) = strict(b, g!(a), g!(bb)) else { lent!(saut_identique_lent::<OUI>) };
        if v == OUI { saut!(c as i16) }
    }
    #[inline(never)] lent saut_identique_lent<OUI: bool> {
        if (*m).strict(g!(a), g!(bb)) == OUI { saut!(c as i16) }
    }
    direct saut_identique_i<OUI: bool> {
        let (x, y) = (g!(a), bb as V);
        if est_ref(x) && x != y && sorte(b, x) == k::NUM { lent!() }
        if (x == y) == OUI { saut!(c as i16) }
    }
    direct non {
        let Some(v) = vrai(b, g!(bb)) else { lent!() };
        s!(a, bool_v(!v))
    }
    direct type_d {
        let Some(t) = type_de(b, g!(bb)) else { lent!() };
        s!(a, racine(m, rac::TYPES + t))
    }
    direct aiguille {
        let (ou, x) = ((pc as *mut u8).offset_from(b) as u32, g!(a));
        let t = &*(*m).commun.as_ptr().add(rang_aiguille(ou, x));
        if t[0] != ou || t[1] != x { lent!(aiguille_lent) }
        pc = pc.add(t[2] as usize)
    }
    #[inline(never)] lent aiguille_lent {
        let x = g!(a);
        // Un nombre à virgule ou un texte sans exemplaire unique passe par les tests eux-mêmes.
        if est_ref(x) && (sorte(b, x) == k::NUM || sorte(b, x) > k::PROXY && l(b, x, 0) & ATOME == 0) { suite!() }
        let consts = l(b, (*sommet(m)).code, 2);
        let (mut j, mut saut) = (0, c);
        while j < c {
            let i = *pc.add(j);
            let pris;
            if i as u16 == Op::SautSegI as u16 {
                pris = x == (i >> 32) as u16 as V
            } else if i as u16 == Op::SautNul as u16 {
                pris = x == NUL
            } else if i as u16 == Op::SautIndef as u16 {
                pris = x == INDEF
            } else if i as u16 == Op::Const as u16 {
                let v = l(b, consts, 2 + (i >> 32) as usize);
                if l(b, v, 0) & ATOME == 0 { suite!() }
                pris = x == v;
                j += 1;
            } else {
                suite!()
            }
            j += 1;
            if pris {
                saut = j + (*pc.add(j - 1) >> 48) as usize;
                break;
            }
        }
        let ou = (pc as *mut u8).offset_from(b) as u32;
        (&mut (*m).commun)[rang_aiguille(ou, x)] = [ou, x, saut as u32, 0, 0];
        pc = pc.add(saut)
    }
    direct saut { saut!((i >> 32) as u32 as i32) }
    direct saut_si<OUI: bool> {
        let Some(v) = vrai(b, g!(a)) else { lent!() };
        if v == OUI { saut!(c as i16) }
    }
    direct saut_vaut<K: u32, OUI: bool> { if (g!(a) == K) == OUI { saut!(c as i16) } }
    direct saut_rien<OUI: bool> {
        let x = g!(a);
        // `bb` : venu d'un `== null`, que `document.all` satisfait.
        if (x & !8 == INDEF || bb != 0 && dda(b, x)) == OUI { saut!(c as i16) }
    }
    direct saut_type<OUI: bool> {
        let Some(t) = type_de(b, g!(a)) else { lent!() };
        if (t == bb) == OUI { saut!(c as i16) }
    }
    direct verifier { if g!(a) == TROU { lent!() } }
    direct cles_suite {
        let (t, n, o) = (g!(bb), g!(bb + 1), g!(bb + 2));
        if val_ent(n) as u32 >= l(b, t, 1) {
            saut!(c as i16);
            suite!()
        }
        if est_ref(o) && sorte(b, o) <= k::PROXY && (l(b, o, 1) != g!(bb + 3) || sorte(b, o) == k::TAB) { lent!() }
        s!(bb + 1, n + 2);
        s!(a, l(b, t, 2 + val_ent(n) as usize))
    }
    direct iter_suite {
        let (t, n) = (g!(bb), g!(bb + 1));
        if !est_ent(n) || !est_ref(t) || l(b, t, 0) & (0xff | PERCE) != k::TAB as u32 || val_ent(n) as u32 >= l(b, t, 4) { lent!() }
        let (n, x) = (val_ent(n) as u32, l(b, t, 3));
        let v = if n < l(b, x, 1) { l(b, x, 2 + n as usize) } else { TROU };
        s!(a, if v == TROU { INDEF } else { v });
        s!(bb + 1, ent(n as i32 + 1))
    }
}

static TABLE: [F; 256] = {
    let mut t: [F; 256] = [sortir; 256];
    macro_rules! t {
        ($($o:ident $f:expr;)*) => { $(t[Op::$o as usize] = $f;)* };
    }
    t! {
        Const constante; Imm imm; Copie copie; Copie2 copie2; LitObj lit_obj; LitTab lit_tab; LireGlobal lire_global; LireCtx lire_ctx::<false>; LireCtxV lire_ctx::<true>;
        EcrireCtx ecrire_ctx; OuvrirCtx ouvrir_ctx; FermerCtx fermer_ctx; NeufObj neuf_obj; NeufTab neuf_tab; Pousser pousser;
        Fermeture fermeture; Lire lire; Ecrire ecrire::<false>; Definir ecrire::<true>; Longueur longueur; LireEl lire_el; EcrireEl ecrire_el;
        Appel appel::<false>; AppelNu appel::<true>; Rendre rendre::<false>; RendreIndef rendre::<true>;
        Add add; AddI add_i; Inc add_i; Numerique numerique; Sous sous; Mult mult; Div reels; Mod modulo; EtK et_k; Num num;
        Et bits::<ET>; Ou bits::<OU>; Oux bits::<OUX>; Gauche bits::<GAUCHE>; Droite bits::<DROITE>; DroiteNS droite_ns;
        Lt compare::<LT>; Le compare::<LE>; Gt compare::<GT>; Ge compare::<GE>;
        SautLt saut_compare::<LT, true>; SautLe saut_compare::<LE, true>; SautGt saut_compare::<GT, true>; SautGe saut_compare::<GE, true>;
        SautPasLt saut_compare::<LT, false>; SautPasLe saut_compare::<LE, false>; SautPasGt saut_compare::<GT, false>; SautPasGe saut_compare::<GE, false>;
        Eg egal::<true>; Ne egal::<false>; SautEg saut_egal::<true>; SautNe saut_egal::<false>;
        Seg identique::<true>; Sne identique::<false>; SautSeg saut_identique::<true>; SautSne saut_identique::<false>;
        SautSegI saut_identique_i::<true>; SautSneI saut_identique_i::<false>;
        Non non; TypeDe type_d; Saut saut; SautV saut_si::<true>; SautF saut_si::<false>;
        SautNul saut_vaut::<NUL, true>; SautPasNul saut_vaut::<NUL, false>; SautIndef saut_vaut::<INDEF, true>; SautPasIndef saut_vaut::<INDEF, false>;
        SautRien saut_rien::<true>; SautPasRien saut_rien::<false>; SautType saut_type::<true>; SautPasType saut_type::<false>;
        Verifier verifier; Aiguille aiguille; Essayer essayer; FinEssai fin_essai; Arguments arguments::<false>; Reste arguments::<true>; Dans dans; ClesDebut cles_debut; ClesSuite cles_suite; IterSuite iter_suite;
    }
    t
};
