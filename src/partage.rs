//! Mémoire partagée entre fils : blocs de `SharedArrayBuffer`, `Atomics` entre agents, attentes.
//!
//! Rien de tout cela ne coûte tant qu'un tampon n'est pas confié à un autre fil : ses octets restent
//! alors dans le tas. Au premier partage ([`extraire`]) ils passent dans un [`Bloc`] hors du tas, à
//! adresse fixe, que chaque moteur désigne par un rang dans [`Fils::blocs`].
use crate::natif::a;
use crate::tas::*;
use crate::vm::{rac, Res, Vm};
use crate::vues;
use std::sync::atomic::{AtomicU16, AtomicU32, AtomicU64, AtomicU8, AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::thread::Thread;
use std::time::{Duration, Instant};

/// Octets partagés. La place du maximum annoncé est réservée d'emblée (le système ne fournit les
/// pages qu'à l'usage) : ils ne bougent jamais.
pub struct Bloc {
    mots: *mut u64,
    nombre: usize,
    longueur: AtomicUsize,
    pub max: i32,
    /// Agents endormis sur une case (en octets), dans l'ordre d'arrivée.
    attentes: Mutex<Vec<(usize, Arc<Attente>)>>,
}
// SAFETY : les accès passent par des pointeurs bruts ; ceux d'`Atomics` sont atomiques, les autres
// suivent le modèle de mémoire de JavaScript, qui admet les courses.
unsafe impl Send for Bloc {}
unsafe impl Sync for Bloc {}
impl Bloc {
    pub fn neuf(octets: &[u8], max: i32) -> Self {
        let nombre = octets.len().max(max.max(0) as usize).div_ceil(8).max(1);
        let mots = Box::into_raw(vec![0u64; nombre].into_boxed_slice()).cast::<u64>();
        // SAFETY : la place réservée couvre `octets`.
        unsafe { std::ptr::copy_nonoverlapping(octets.as_ptr(), mots.cast(), octets.len()) };
        Bloc { mots, nombre, longueur: AtomicUsize::new(octets.len()), max, attentes: Mutex::new(vec![]) }
    }
    pub fn longueur(&self) -> usize {
        self.longueur.load(SeqCst)
    }
    /// Un tampon partagé ne fait que grandir.
    pub fn agrandir(&self, n: usize) {
        self.longueur.fetch_max(n.min(self.nombre * 8), SeqCst);
    }
    pub fn debut(&self) -> *mut u8 {
        self.mots.cast()
    }
    /// Réveille au plus `combien` agents endormis en `place`.
    fn reveiller(&self, place: usize, combien: usize) -> usize {
        let mut l = self.attentes.lock().unwrap_or_else(|e| e.into_inner());
        let mut n = 0;
        l.retain(|(p, x)| {
            if *p != place || n >= combien {
                return true;
            }
            // Une attente expirée se retire d'elle-même ; elle ne compte pas.
            if x.etat.compare_exchange(DORT, REVEILLE, SeqCst, SeqCst).is_ok() {
                n += 1;
                x.fil.unpark();
            }
            false
        });
        n
    }
    /// Met l'agent dans la file si la case vaut encore `attendu`.
    fn inscrire(&self, place: usize, taille: usize, attendu: u64) -> Option<Arc<Attente>> {
        let mut l = self.attentes.lock().unwrap_or_else(|e| e.into_inner());
        // SAFETY : `place` est alignée et dans le bloc (vérifié par l'appelant).
        if unsafe { charger(self.debut().add(place), taille) } != attendu {
            return None;
        }
        let x = Arc::new(Attente { etat: AtomicU8::new(DORT), fil: std::thread::current() });
        l.push((place, x.clone()));
        Some(x)
    }
    /// Fin d'une attente sans réveil ; rend faux si le réveil est arrivé entre-temps.
    fn renoncer(&self, x: &Arc<Attente>) -> bool {
        let perdu = x.etat.compare_exchange(DORT, EXPIRE, SeqCst, SeqCst).is_ok();
        if perdu {
            self.attentes.lock().unwrap_or_else(|e| e.into_inner()).retain(|(_, y)| !Arc::ptr_eq(x, y));
        }
        perdu
    }
}
impl Drop for Bloc {
    fn drop(&mut self) {
        // SAFETY : rendu tel qu'il a été pris.
        drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(self.mots, self.nombre)) });
    }
}
const DORT: u8 = 0;
const REVEILLE: u8 = 1;
const EXPIRE: u8 = 2;
pub struct Attente {
    etat: AtomicU8,
    fil: Thread,
}
/// Ce qu'un moteur garde de ses échanges avec d'autres fils.
#[derive(Default)]
pub struct Fils {
    pub blocs: Vec<Arc<Bloc>>,
    /// `waitAsync` en cours sur un bloc : numéro, attente, bloc, échéance.
    asynchrones: Vec<(i32, Arc<Attente>, u32, Option<Instant>)>,
    suivant: i32,
    pub agents: Option<crate::agents::Salon>,
}
pub fn fils(m: &mut Vm) -> &mut Fils {
    m.fils.get_or_insert_with(Default::default)
}

unsafe fn charger(p: *const u8, taille: usize) -> u64 {
    match taille {
        1 => (*p.cast::<AtomicU8>()).load(SeqCst) as u64,
        2 => (*p.cast::<AtomicU16>()).load(SeqCst) as u64,
        4 => (*p.cast::<AtomicU32>()).load(SeqCst) as u64,
        _ => (*p.cast::<AtomicU64>()).load(SeqCst),
    }
}
/// Lit puis écrit `f(lu)` d'un seul tenant (`None` : ne rien écrire) ; rend la valeur lue.
#[allow(deprecated)] // `try_update` n’existe pas avant Rust 1.95.
unsafe fn modifier(p: *mut u8, taille: usize, f: impl Fn(u64) -> Option<u64>) -> u64 {
    macro_rules! boucle {
        ($a:ty, $t:ty) => {
            match (*p.cast::<$a>()).fetch_update(SeqCst, SeqCst, |x| f(x as u64).map(|y| y as $t)) {
                Ok(x) | Err(x) => x as u64,
            }
        };
    }
    match taille {
        1 => boucle!(AtomicU8, u8),
        2 => boucle!(AtomicU16, u16),
        4 => boucle!(AtomicU32, u32),
        _ => boucle!(AtomicU64, u64),
    }
}

/// Bloc du tampon de `o`, créé au premier partage.
pub fn extraire(m: &mut Vm, o: V) -> Option<Arc<Bloc>> {
    let t = vues::tampon_de(m, o)?;
    if let Some(i) = vues::externe(m, t) {
        return Some(fils(m).blocs[i].clone());
    }
    if vues::drapeaux(m, t) & vues::PARTAGE == 0 {
        return None;
    }
    let b = Arc::new(Bloc::neuf(vues::octets(m, t), vues::maximum(m, t)));
    brancher(m, t, b.clone());
    Some(b)
}
/// Blocs en transit dans un message entre deux fils : numéro → bloc, tant que quelqu'un le tient.
static PUBLIES: Mutex<Vec<std::sync::Weak<Bloc>>> = Mutex::new(Vec::new());
/// Numéro sous lequel un autre moteur retrouvera le tampon `o` (`postMessage`).
pub fn publier(m: &mut Vm, o: V) -> Option<u32> {
    let b = extraire(m, o)?;
    let mut l = PUBLIES.lock().unwrap_or_else(|e| e.into_inner());
    let i = l.iter().position(|x| std::ptr::eq(x.as_ptr(), Arc::as_ptr(&b))).unwrap_or_else(|| {
        l.push(Arc::downgrade(&b));
        l.len() - 1
    });
    Some(i as u32)
}
/// Branche le `SharedArrayBuffer` vide `o` sur le bloc publié sous ce numéro.
pub fn reprendre(m: &mut Vm, o: V, numero: u32) {
    let b = PUBLIES.lock().unwrap_or_else(|e| e.into_inner()).get(numero as usize).and_then(|x| x.upgrade());
    if let Some(b) = b {
        recevoir(m, o, b);
    }
}
fn brancher(m: &mut Vm, t: R, b: Arc<Bloc>) {
    let l = &mut fils(m).blocs;
    let i = l.len();
    let (longueur, max) = (b.longueur(), b.max);
    l.push(b);
    vues::externaliser(m, t, i, longueur, max);
}
/// Fait du `SharedArrayBuffer` vide `o` une vue du bloc `b`, reçu d'un autre fil.
pub fn recevoir(m: &mut Vm, o: V, b: Arc<Bloc>) {
    if let Some(t) = vues::tampon_de(m, o) {
        brancher(m, t, b);
    }
}

/// Bloc, place (en octets), taille et genre de l'élément `i` de la vue `ta`.
fn case(m: &mut Vm, ta: V, i: V) -> Result<(u32, usize, usize, u32), ()> {
    let (t, d, g) = (m.t.l(ta, 3), m.t.l(ta, 4), m.t.l(ta, 6));
    let i = m.num(i)? as usize;
    let taille = vues::GENRES[g as usize] as usize;
    let place = d as usize + i * taille;
    match vues::externe(m, t) {
        Some(b) if place + taille <= fils(m).blocs[b].longueur() => Ok((b as u32, place, taille, g)),
        _ => Err(m.erreur("RangeError: Invalid atomic access index")),
    }
}
/// `N.atomique(quoi, vue, indice, valeur, remplacement)` sur un bloc partagé ; rend la valeur d'avant.
pub fn atomique(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (quoi, ta, i) = (val_ent(a(m, b, n, 0)), a(m, b, n, 1), a(m, b, n, 2));
    let (bloc, place, taille, g) = case(m, ta, i)?;
    let lire = |m: &mut Vm, v: V| vues::convertir(m, v, g);
    // `load` n'a pas d'opérande, `compareExchange` en a deux.
    let x = if quoi == 4 { 0 } else { lire(m, a(m, b, n, 3))? };
    let y = if quoi == 2 { lire(m, a(m, b, n, 4))? } else { 0 };
    let masque = if taille == 8 { u64::MAX } else { (1 << (8 * taille)) - 1 };
    let p = fils(m).blocs[bloc as usize].debut();
    // SAFETY : `case` a vérifié la place, alignée comme la vue.
    let avant = unsafe {
        let p = p.add(place);
        match quoi {
            0 => modifier(p, taille, |v| Some(v.wrapping_add(x))),
            1 => modifier(p, taille, |v| Some(v & x)),
            2 => modifier(p, taille, |v| (v == x & masque).then_some(y)),
            3 | 6 => modifier(p, taille, |_| Some(x)),
            4 => charger(p, taille),
            5 => modifier(p, taille, |v| Some(v | x)),
            7 => modifier(p, taille, |v| Some(v.wrapping_sub(x))),
            _ => modifier(p, taille, |v| Some(v ^ x)),
        }
    };
    Ok(vues::valeur(m, avant, g))
}
/// `N.notifier(vue, indice, combien)`
pub fn notifier(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (ta, i, c) = (a(m, b, n, 0), a(m, b, n, 1), a(m, b, n, 2));
    let c = m.num(c)?;
    let (bloc, place, ..) = case(m, ta, i)?;
    let k = fils(m).blocs[bloc as usize].reveiller(place, c.min(1e9) as usize);
    Ok(ent(k as i32))
}
fn delai(m: &mut Vm, v: V) -> Result<Option<Instant>, ()> {
    let x = m.num(v)?;
    Ok((x < 1e12).then(|| Instant::now() + Duration::from_secs_f64(x.max(0.0) / 1e3)))
}
/// `N.attendre(vue, indice, valeur, délai, asynchrone)` : `'ok'`, `'not-equal'`, `'timed-out'`, ou pour
/// une attente asynchrone inscrite son numéro.
pub fn attendre(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (ta, i, v, q, asy) = (a(m, b, n, 0), a(m, b, n, 1), a(m, b, n, 2), a(m, b, n, 3), a(m, b, n, 4));
    let (bloc, place, taille, g) = case(m, ta, i)?;
    let attendu = vues::convertir(m, v, g)? & if taille == 8 { u64::MAX } else { (1 << (8 * taille)) - 1 };
    let fin = delai(m, q)?;
    let asy = m.vrai(asy);
    let le_bloc = fils(m).blocs[bloc as usize].clone();
    let texte = |m: &mut Vm, s: &str| Ok(m.t.texte(s));
    let Some(x) = le_bloc.inscrire(place, taille, attendu) else { return texte(m, "not-equal") };
    if asy {
        if fin.is_some_and(|f| f <= Instant::now()) {
            let perdu = le_bloc.renoncer(&x);
            return texte(m, if perdu { "timed-out" } else { "ok" });
        }
        let f = fils(m);
        f.suivant += 1;
        let k = f.suivant;
        f.asynchrones.push((k, x, bloc, fin));
        return Ok(ent(k));
    }
    // L'hôte borne la durée d'un script : une page ne dort pas au-delà.
    let fin = match (fin, m.echeance) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    };
    while x.etat.load(SeqCst) == DORT {
        match fin {
            None => std::thread::park(),
            Some(f) => {
                let reste = f.saturating_duration_since(Instant::now());
                if reste.is_zero() {
                    if le_bloc.renoncer(&x) {
                        return texte(m, "timed-out");
                    }
                    break;
                }
                std::thread::park_timeout(reste);
            }
        }
    }
    texte(m, "ok")
}
/// Retire la première attente réveillée ou expirée : son numéro, négatif si elle a expiré.
fn prete(f: &mut Fils) -> Option<i32> {
    let maintenant = Instant::now();
    let i = f.asynchrones.iter().position(|(_, x, b, fin)| x.etat.load(SeqCst) == REVEILLE || (fin.is_some_and(|f| f <= maintenant) && f.blocs[*b as usize].renoncer(x)))?;
    let (k, x, ..) = f.asynchrones.remove(i);
    Some(if x.etat.load(SeqCst) == REVEILLE { k } else { -k })
}
/// `N.attenteReveillee()` : après un `notify`, les attentes de ce moteur à résoudre.
pub fn reveillee(m: &mut Vm, _: u32, _: u32, _: bool) -> Res {
    Ok(m.fils.as_deref_mut().and_then(prete).map_or(ent(0), ent))
}
/// `N.partager(tampon)` : ses octets sortent du tas, d'autres fils pourront les atteindre.
pub fn externaliser(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let o = a(m, b, n, 0);
    extraire(m, o);
    Ok(INDEF)
}
impl Vm {
    pub fn attentes_en_cours(&self) -> bool {
        self.fils.as_ref().is_some_and(|f| !f.asynchrones.is_empty())
    }
    /// Résout les `waitAsync` réveillés ou expirés ; rend vrai s'il y en avait. Ne bloque pas.
    pub fn recolter_attentes(&mut self) -> bool {
        let mut fait = false;
        while let Some(k) = self.fils.as_deref_mut().and_then(prete) {
            let f = self.rac[rac::ATTENTES];
            let _ = self.appeler_sommet(f, INDEF, &[ent(k)]);
            fait = true;
        }
        fait
    }
    /// Vide les tâches, puis dort tant que des `waitAsync` sont en cours. Pour un hôte sans autre
    /// boucle d'événements (ligne de commande, agents) ; une page appelle [`Vm::recolter_attentes`].
    pub fn vider_taches_et_attendre(&mut self) -> Vec<String> {
        let mut erreurs = self.vider_taches();
        loop {
            if self.recolter_attentes() {
                erreurs.extend(self.vider_taches());
                continue;
            }
            let Some(f) = self.fils.as_ref().filter(|f| !f.asynchrones.is_empty()) else { return erreurs };
            match f.asynchrones.iter().filter_map(|x| x.3).min() {
                Some(fin) => std::thread::park_timeout(fin.saturating_duration_since(Instant::now())),
                None => std::thread::park(),
            }
        }
    }
}
