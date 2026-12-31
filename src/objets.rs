//! Objets vus de JavaScript : clés, descripteurs, proxys, itérateurs, `Reflect`.
use crate::vues;
use crate::code::*;
use crate::compile::Globales;
use crate::natif::{a, ceci_simple, copier_props, etaler, map_avance, numero, vals_de};
use crate::tas::*;
use crate::vm::{rac, Res, Trouve, Vm, ACCES, CACHEE, CASE, FIXE, LECTURE};

type Rs<T> = Result<T, ()>;

pub fn symbole(m: &mut Vm, d: V, prive: bool) -> R {
    let e = m.t.texte(&format!("{}", m.t.epoque ^ m.t.haut.wrapping_mul(2654435761)));
    let h = m.t.empreinte(e);
    let r = m.t.neuf(k::SYM, 4);
    m.t.e(r, 1, h);
    m.t.e(r, 2, d);
    m.t.e(r, 3, prive as u32);
    r
}
/// Symbole invisible des scripts, comme un nom privé, mais qui peut manquer : on lit alors `undefined`.
pub fn symbole_cache(m: &mut Vm) -> R {
    let r = symbole(m, INDEF, true);
    m.t.e(r, 3, 3);
    r
}
pub fn cle_de_symbole(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (s, l) = (a(m, b, n, 0), m.rac[rac::SYMS]);
    if !m.t.est(s, k::SYM) {
        return Err(m.erreur("TypeError: Symbol.keyFor requires a symbol"));
    }
    Ok(if (0..m.t.l(l, 1) as usize).any(|i| m.t.l(l, 2 + i) == s) { m.t.l(s, 2) } else { INDEF })
}

// ---- clés ----
/// Clés propres et leurs drapeaux : indices, textes, symboles. Pas de proxy ici.
fn lister(m: &mut Vm, o: V) -> Vec<(R, u32)> {
    let mut l = vec![];
    let (n, dr) = if m.t.est_texte(o) {
        (m.t.l(o, 1), LECTURE | FIXE)
    } else if m.t.est(o, k::TAB) {
        (m.t.l(o, 4), match m.t.l(o, 0) & (FIGE | INEXT) { 0 => 0, INEXT => FIXE, _ => LECTURE | FIXE })
    } else {
        (0, 0)
    };
    // Un tableau percé peut être bien plus long que ses cases.
    let n = if m.t.est(o, k::TAB) { n.min(if m.t.l(o, 3) == 0 { 0 } else { m.t.l(m.t.l(o, 3), 1) }) } else { n };
    for i in 0..n {
        if m.t.est_texte(o) || m.el(o, i) != TROU {
            let c = m.txt_ent(i as i32);
            l.push((m.t.atome(c), dr));
        }
    }
    if m.t.est(o, k::OBJ) && m.t.l(o, 0) & EMBALLE != 0 {
        let s = m.propre(o, m.rac[rac::S_INTERNE]).unwrap_or(m.rac[rac::T_VIDE]);
        for i in 0..m.t.l(s, 1) {
            let c = m.txt_ent(i as i32);
            l.push((m.t.atome(c), LECTURE | FIXE));
        }
    }
    if m.t.est(o, k::VUE) && m.t.l(o, 6) != vues::DATAVIEW {
        for i in 0..vues::longueur(m, o).unwrap_or(0) {
            let c = m.txt_ent(i as i32);
            l.push((m.t.atome(c), 0));
        }
    }
    let perce = m.t.est(o, k::TAB) && m.t.l(o, 0) & PERCE != 0;
    if m.t.est(o, k::TAB) && m.t.l(o, 0) & ARGS != 0 {
        if m.t.l(o, 5) & LONGUEUR_PROPRE == 0 {
            l.push((m.rac[rac::A_LENGTH], CACHEE));
            l.push((m.rac[rac::S_ITER], CACHEE));
        }
    } else if m.t.est_texte(o) || m.t.est(o, k::TAB) {
        l.push((m.rac[rac::A_LENGTH], CACHEE | FIXE));
    }
    if m.t.est(o, k::FON) {
        for i in [rac::A_LENGTH, rac::A_NAME, rac::A_PROTOTYPE] {
            // Passée dans la forme, elle y a ses droits.
            if m.case(m.t.l(o, 1), m.rac[i]).is_none() && m.speciale(o, m.rac[i]).is_some() {
                // `prototype` n'est pas configurable.
                l.push((m.rac[i], CACHEE | if i == rac::A_PROTOTYPE { FIXE } else { 0 }));
            }
        }
    }
    if !m.t.est_objet(o) {
        return l;
    }
    if m.t.l(o, 0) & GLOBAL != 0 {
        let g = m.glob_de(o);
        for (i, s) in m.noms.clone().iter().enumerate() {
            if m.t.l(g, 2 + i) != TROU {
                l.push((m.nom(s), if (i as i32) < val_ent(m.rac[rac::N_BASE]) { CACHEE } else { 0 }));
            }
        }
    }
    let f = m.t.l(o, 1);
    let mut p = cles_de_forme(m, o);
    p.retain(|&c| !m.prive(c));
    p.sort_by_key(|&c| if m.t.sorte(c) == k::SYM { u64::MAX } else { m.indice(c).map_or(u64::MAX - 1, |i| i as u64) });
    for c in p {
        let d = m.chercher(f, c).unwrap() & !CASE;
        if !l.iter().any(|x| x.0 == c) {
            l.push((c, d));
        }
    }
    if m.t.est(o, k::FON) {
        // `length` puis `name` en tête, qu'ils soient calculés ou posés.
        let (a, b) = (m.rac[rac::A_LENGTH], m.rac[rac::A_NAME]);
        l.sort_by_key(|x| if x.0 == a { 0 } else if x.0 == b { 1 } else { 2 });
    }
    if perce {
        // Les indices d'abord, dans l'ordre, d'où qu'ils viennent (le tri est stable).
        l.sort_by_key(|x| m.indice(x.0).map_or(u64::MAX, |i| i as u64));
    }
    l
}
/// Clés rangées dans la forme, dans l'ordre de leur ajout.
pub fn cles_de_forme(m: &mut Vm, o: V) -> Vec<R> {
    let f = m.t.l(o, 1);
    let mut p = vec![];
    if m.t.l(f, 0) & DICO != 0 {
        for i in 0..m.nombre(f) as usize {
            p.push(m.t.l(m.t.l(f, 9), 2 + i));
        }
    } else {
        let mut x = f;
        while x != 0 && m.t.l(x, 3) != 0 {
            p.push(m.t.l(x, 3));
            x = m.t.l(x, 2);
        }
        p.reverse();
    }
    p
}
/// Piège d'un proxy : (cible, gestionnaire, fonction), sans fonction s'il n'est pas posé.
fn piege(m: &mut Vm, o: R, nom: &'static str) -> Rs<(V, V, Option<V>)> {
    let (c, g) = m.proxy(o)?;
    let nom = m.nom_fixe(nom);
    let f = m.lire(g, nom)?;
    Ok((c, g, if matches!(f, INDEF | NUL) { None } else { Some(f) }))
}
pub fn cles_propres(m: &mut Vm, o: V) -> Rs<Vec<R>> {
    if m.t.est(o, k::PROXY) {
        let (c, g, f) = piege(m, o, "ownKeys")?;
        let Some(f) = f else { return cles_propres(m, c) };
        let r = m.appeler(f, g, &[c])?;
        let r = en_tableau(m, r)?;
        let mut l = vec![];
        let mut vus = rustc_hash::FxHashSet::default();
        for i in 0..m.t.l(r, 4) {
            let x = m.el(r, i);
            if x == TROU || !(m.t.est_texte(x) || m.t.est(x, k::SYM)) {
                return Err(refuse_proxy(m, "ownKeys"));
            }
            let x = m.cle(x)?;
            if !vus.insert(x) {
                return Err(refuse_proxy(m, "ownKeys"));
            }
            l.push(x);
        }
        // Une propriété non configurable ne se cache pas ; une cible non extensible a exactement ces clés.
        let ext = extensible(m, c)?;
        let cibles = cles_propres(m, c)?;
        for &x in &cibles {
            let fixe = descripteur(m, c, x)?.is_some_and(|d| d.1 & FIXE != 0);
            if (fixe || !ext) && !vus.contains(&x) {
                return Err(refuse_proxy(m, "ownKeys"));
            }
        }
        if !ext && cibles.len() != l.len() {
            return Err(refuse_proxy(m, "ownKeys"));
        }
        return Ok(l);
    }
    Ok(lister(m, o).into_iter().map(|x| x.0).collect())
}
/// Clés énumérables propres, avec ou sans les symboles.
pub fn cles_de(m: &mut Vm, o: V, symboles: bool) -> Rs<Vec<R>> {
    if !m.t.est(o, k::PROXY) {
        return Ok(lister(m, o).into_iter().filter(|x| x.1 & CACHEE == 0 && (symboles || m.t.sorte(x.0) != k::SYM)).map(|x| x.0).collect());
    }
    let mut l = vec![];
    for c in cles_propres(m, o)? {
        if (symboles || m.t.sorte(c) != k::SYM) && descripteur(m, o, c)?.is_some_and(|d| d.1 & CACHEE == 0) {
            l.push(c);
        }
    }
    Ok(l)
}
pub fn cles_enum(m: &mut Vm, o: V) -> Rs<Vec<R>> {
    cles_de(m, o, true)
}
/// Valeur (ou paire d'accesseurs) et drapeaux d'une propriété propre.
pub fn descripteur(m: &mut Vm, o: V, c: R) -> Rs<Option<(V, u32)>> {
    if m.t.est(o, k::PROXY) {
        let (x, g, f) = piege(m, o, "getOwnPropertyDescriptor")?;
        let Some(f) = f else { return descripteur(m, x, c) };
        let d = m.appeler(f, g, &[x, c])?;
        if d != INDEF && !m.t.est_objet(d) {
            return Err(refuse_proxy(m, "getOwnPropertyDescriptor"));
        }
        let cible = descripteur(m, x, c)?;
        if d == INDEF {
            if let Some(t) = cible {
                if t.1 & FIXE != 0 || !extensible(m, x)? {
                    return Err(refuse_proxy(m, "getOwnPropertyDescriptor"));
                }
            }
            return Ok(None);
        }
        let ext = extensible(m, x)?;
        let r = lire_desc(m, d, None)?;
        let valide = match cible {
            None => ext && r.1 & FIXE == 0,
            Some(t) => compatible(m, r, t) && !(r.1 & FIXE != 0 && (t.1 & FIXE == 0 || (r.1 & (ACCES | LECTURE) == LECTURE && t.1 & (ACCES | LECTURE) == 0))),
        };
        if !valide {
            return Err(refuse_proxy(m, "getOwnPropertyDescriptor"));
        }
        return Ok(Some(r));
    }
    if !m.t.est_objet(o) {
        let (x, i) = (m.trouver(o, c), m.indice(c));
        return Ok(match x {
            Trouve::Valeur(v) if m.t.est_texte(o) && (i.is_some() || c == m.rac[rac::A_LENGTH]) => Some((v, LECTURE | FIXE | if i.is_none() { CACHEE } else { 0 })),
            _ => None,
        });
    }
    if m.t.est(o, k::VUE) && m.t.l(o, 6) != vues::DATAVIEW {
        if let Some(n) = vues::numerique(m, c) {
            let dr = if vues::immuable(m, o) { LECTURE | FIXE } else { 0 };
            return Ok(vues::rang(m, o, n).map(|i| (vues::element(m, o, i), dr)));
        }
    }
    if m.t.est(o, k::OBJ) && m.t.l(o, 0) & EMBALLE != 0 && m.indice(c).is_some() {
        if let Some(v) = m.speciale(o, c) {
            return Ok(Some((v, LECTURE | FIXE)));
        }
    }
    let f = m.t.l(o, 1);
    if let Some(x) = m.case(f, c) {
        let v = m.lire_case(o, m.lignes(f), x & CASE);
        return Ok(Some((v, x & !CASE)));
    }
    Ok(match m.trouver_propre(o, c) {
        Some(Trouve::Valeur(v)) => {
            let fige = if m.t.l(o, 0) & FIGE != 0 { LECTURE | FIXE } else { 0 };
            let dr = match m.t.sorte(o) {
                k::TAB if m.t.l(o, 0) & ARGS != 0 && (c == m.rac[rac::A_LENGTH] || c == m.rac[rac::S_ITER]) => CACHEE | fige,
                k::TAB if c == m.rac[rac::A_LENGTH] => CACHEE | FIXE | fige | if m.t.l(o, 5) & LONGUEUR_FIXE != 0 { LECTURE } else { 0 },
                k::TAB => fige,
                k::FON if c == m.rac[rac::A_PROTOTYPE] => CACHEE | FIXE | if est_ref(m.t.l(o, 3)) && val_ent(m.t.l(m.t.l(o, 3), 5)) as u32 & F_CLASSE != 0 { LECTURE } else { 0 },
                k::FON if c == m.rac[rac::A_CALLER] || c == m.rac[rac::A_ARGUMENTS] => CACHEE | LECTURE | FIXE,
                k::FON => CACHEE | LECTURE,
                _ if m.t.l(o, 0) & GLOBAL != 0 => {
                    let n = m.rust(c);
                    let i = m.index(&n);
                    if i < val_ent(m.rac[rac::N_BASE]) as u32 {
                        CACHEE
                    } else if m.globales_fixes.contains(&i) {
                        FIXE
                    } else {
                        0
                    }
                }
                _ => 0,
            };
            Some((v, dr))
        }
        _ => None,
    })
}
#[cold]
fn refuse_proxy(m: &mut Vm, piege: &str) {
    m.erreur(&format!("TypeError: '{piege}' on proxy: trap result is incompatible with the target"))
}
/// `IsCompatiblePropertyDescriptor` pour une description complète, face à celle de la cible.
fn compatible(m: &mut Vm, (v, dr): (V, u32), (w, x): (V, u32)) -> bool {
    if x & FIXE == 0 {
        return true;
    }
    if dr & FIXE == 0 || (dr ^ x) & (CACHEE | ACCES) != 0 {
        return false;
    }
    if x & ACCES != 0 {
        m.t.l(v, 2) == m.t.l(w, 2) && m.t.l(v, 3) == m.t.l(w, 3)
    } else {
        x & LECTURE == 0 || (dr & LECTURE != 0 && meme_valeur(m, v, w))
    }
}
/// `ToPropertyDescriptor` puis `FromPropertyDescriptor` : le piège reçoit un objet neuf, des seuls
/// champs donnés.
fn normaliser(m: &mut Vm, d: V) -> Rs<V> {
    if !m.t.est_objet(d) {
        return Err(m.erreur("TypeError: Property description must be an object"));
    }
    let mut champs = vec![];
    for n in ["enumerable", "configurable", "value", "writable", "get", "set"] {
        if let Some(mut v) = champ(m, d, n)? {
            if matches!(n, "enumerable" | "configurable" | "writable") {
                v = bool_v(m.vrai(v));
            } else if n != "value" && v != INDEF && !m.appelable(v) {
                return Err(m.erreur("TypeError: Getter must be a function"));
            }
            champs.push((n, v));
        }
    }
    if champs.iter().any(|x| matches!(x.0, "get" | "set")) && champs.iter().any(|x| matches!(x.0, "value" | "writable")) {
        return Err(m.erreur("TypeError: Invalid property descriptor"));
    }
    let o = m.objet();
    for (n, v) in champs {
        let n = m.nom(n);
        m.definir(o, n, v, 0);
    }
    Ok(o)
}
/// `ToPropertyDescriptor` puis sa remise en objet, pour `Object.defineProperties`.
pub fn normaliser_desc(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let d = a(m, b, n, 0);
    normaliser(m, d)
}
/// Après un piège `defineProperty` qui a dit oui.
fn verifier_definition(m: &mut Vm, cible: V, c: R, d: V) -> Rs<()> {
    let t = descripteur(m, cible, c)?;
    let ext = extensible(m, cible)?;
    let (e, k, v, w, g, s) = (champ(m, d, "enumerable")?, champ(m, d, "configurable")?, champ(m, d, "value")?, champ(m, d, "writable")?, champ(m, d, "get")?, champ(m, d, "set")?);
    let fige = k == Some(FAUX);
    let valide = match t {
        None => ext && !fige,
        Some((tv, x)) => {
            let libre = x & FIXE == 0;
            let accesseur = g.is_some() || s.is_some();
            let donnee = v.is_some() || w.is_some();
            let permis = libre
                || (k != Some(VRAI)
                    && e.is_none_or(|e| (e == VRAI) == (x & CACHEE == 0))
                    && !(accesseur && x & ACCES == 0)
                    && !(donnee && x & ACCES != 0)
                    && if x & ACCES != 0 {
                        g.is_none_or(|g| g == m.t.l(tv, 2)) && s.is_none_or(|s| s == m.t.l(tv, 3))
                    } else {
                        x & LECTURE == 0 || (w != Some(VRAI) && v.is_none_or(|v| meme_valeur(m, v, tv)))
                    });
            permis && !(fige && libre) && !(x & (FIXE | ACCES | LECTURE) == FIXE && w == Some(FAUX))
        }
    };
    if valide { Ok(()) } else { Err(refuse_proxy(m, "defineProperty")) }
}
fn champ(m: &mut Vm, d: V, n: &str) -> Rs<Option<V>> {
    let c = m.nom(n);
    if dans(m, d, c)? { m.lire(d, c).map(Some) } else { Ok(None) }
}
/// Objet descripteur → valeur et drapeaux, complétés par la propriété existante.
fn lire_desc(m: &mut Vm, d: V, avant: Option<(V, u32)>) -> Rs<(V, u32)> {
    if !m.t.est_objet(d) {
        return Err(m.erreur("TypeError: Property description must be an object"));
    }
    let mut dr = avant.map_or(CACHEE | FIXE | LECTURE, |x| x.1 & !ACCES);
    for (n, b) in [("enumerable", CACHEE), ("configurable", FIXE), ("writable", LECTURE)] {
        if let Some(v) = champ(m, d, n)? {
            dr = if m.vrai(v) { dr & !b } else { dr | b };
        }
    }
    let (g, s, v) = (champ(m, d, "get")?, champ(m, d, "set")?, champ(m, d, "value")?);
    if g.is_some() || s.is_some() {
        if v.is_some() || champ(m, d, "writable")?.is_some() {
            return Err(m.erreur("TypeError: Invalid property descriptor. Cannot both specify accessors and a value or writable attribute"));
        }
        for f in [g, s].into_iter().flatten() {
            if f != INDEF && !m.appelable(f) {
                return Err(m.erreur("TypeError: Getter must be a function"));
            }
        }
        let (og, os) = avant.filter(|x| x.1 & ACCES != 0).map_or((INDEF, INDEF), |x| (m.t.l(x.0, 2), m.t.l(x.0, 3)));
        let p = vals_de(m, &[g.unwrap_or(og), s.unwrap_or(os)]);
        return Ok((p, dr & !LECTURE | ACCES));
    }
    match (v, avant) {
        (None, Some((p, x))) if x & ACCES != 0 && champ(m, d, "writable")?.is_none() => Ok((p, dr & !LECTURE | ACCES)),
        // `writable` seul change un accesseur en donnée.
        (None, Some((_, x))) if x & ACCES != 0 => Ok((INDEF, dr)),
        // Un accesseur qui devient une donnée repart des droits par défaut.
        (v, Some((_, x))) if x & ACCES != 0 => {
            let dr = if champ(m, d, "writable")?.is_none() { dr | LECTURE } else { dr };
            Ok((v.unwrap_or(INDEF), dr))
        }
        (v, _) => Ok((v.or(avant.map(|x| x.0)).unwrap_or(INDEF), dr)),
    }
}
/// `Object.defineProperty` ; faux si l'objet refuse.
fn poser_desc(m: &mut Vm, o: V, c: R, d: V) -> Rs<bool> {
    if m.t.est(o, k::PROXY) {
        let (x, g, f) = piege(m, o, "defineProperty")?;
        return match f {
            Some(f) => {
                let d = normaliser(m, d)?;
                let r = m.appeler(f, g, &[x, c, d])?;
                if !m.vrai(r) {
                    return Ok(false);
                }
                verifier_definition(m, x, c, d)?;
                Ok(true)
            }
            None => poser_desc(m, x, c, d),
        };
    }
    if m.t.est(o, k::FON) && (c == m.rac[rac::A_NAME] || c == m.rac[rac::A_LENGTH]) {
        m.poser_nom_longueur(o);
    }
    let avant = descripteur(m, o, c)?;
    let (mut v, dr) = lire_desc(m, d, avant)?;
    // La longueur d'un tableau est convertie en nombre avant d'être comparée.
    if dr & ACCES == 0 && c == m.rac[rac::A_LENGTH] && m.t.est(o, k::TAB) && m.t.l(o, 0) & ARGS == 0 {
        let x = m.num(v)?;
        if x as u32 as f64 != x {
            return Err(m.erreur("RangeError: Invalid array length"));
        }
        v = m.t.nombre(x);
    }
    if m.t.est(o, k::VUE) && m.t.l(o, 6) != vues::DATAVIEW {
        if let Some(n) = vues::numerique(m, c) {
            // Seule la valeur d'un élément valide peut changer ; ses droits sont fixes.
            let Some((w, x)) = avant else { return Ok(false) };
            if dr != x {
                return Ok(false);
            }
            if x & LECTURE != 0 {
                return Ok(meme_valeur(m, v, w));
            }
            if champ(m, d, "value")?.is_some() {
                vues::ecrire_el(m, o, n, v)?;
            }
            return Ok(true);
        }
    }
    match avant {
        Some((w, x)) if x & FIXE != 0 => {
            let meme = if x & dr & ACCES != 0 { m.t.l(v, 2) == m.t.l(w, 2) && m.t.l(v, 3) == m.t.l(w, 3) } else { meme_valeur(m, v, w) };
            let ecrit = x & (LECTURE | ACCES) == 0 && dr & ACCES == 0;
            if (dr ^ x) & !LECTURE != 0 || (x & LECTURE != 0 && dr & LECTURE == 0) || (!meme && !ecrit) {
                return Ok(false);
            }
        }
        None if m.t.l(o, 0) & INEXT != 0 => return Ok(false),
        _ => {}
    }
    if m.t.sorte(o) == k::TAB {
        let au_dela = m.indice(c).is_some_and(|i| i >= m.t.l(o, 4));
        if m.t.l(o, 0) & ARGS != 0 {
            if au_dela || c == m.rac[rac::A_LENGTH] || c == m.rac[rac::S_ITER] {
                m.detacher(o);
            }
        } else if au_dela && m.t.l(o, 5) & LONGUEUR_FIXE != 0 {
            return Ok(false);
        }
    }
    match m.t.sorte(o) {
        k::TAB if c == m.rac[rac::A_LENGTH] && m.t.l(o, 0) & ARGS == 0 => {
            if dr & ACCES != 0 {
                return Ok(false);
            }
            // Non modifiable : la valeur, déjà vérifiée identique, n'est pas réécrite.
            if m.t.l(o, 5) & LONGUEUR_FIXE == 0 {
                let r = m.ecrire(o, c, v);
                if dr & LECTURE != 0 {
                    let d = m.t.l(o, 5);
                    m.t.e(o, 5, d | LONGUEUR_FIXE);
                    let h = m.t.l(o, 0);
                    m.t.e(o, 0, h | PERCE);
                }
                r?;
            }
        }
        k::TAB if m.indice(c).is_some() => {
            let i = m.indice(c).unwrap();
            let f = m.t.l(o, 1);
            if dr == 0 && m.case(f, c).is_none() {
                m.ecrire(o, c, v)?;
            } else {
                // Accesseur ou droits à part : la propriété rejoint la forme.
                m.percer(o, i, c, v, dr)?;
            }
        }
        k::FON if c == m.rac[rac::A_PROTOTYPE] && dr & ACCES == 0 && m.speciale(o, c).is_some() => {
            m.t.ev(o, 6, v);
            // Devenu non modifiable : noté dans la forme, où l'écriture regarde.
            if dr & LECTURE != 0 {
                m.redefinir(o, c, v, dr);
            }
        }
        _ => {
            // Globale en accesseur ou à attributs particuliers : propriété de l'objet global.
            if m.t.l(o, 0) & GLOBAL != 0 && m.t.sorte(c) != k::SYM && (dr != 0 || m.case(m.t.l(o, 1), c).is_some()) {
                let n = m.rust(c);
                let i = m.index(&n);
                m.t.e(m.glob_de(o), 2 + i as usize, TROU);
            }
            m.redefinir(o, c, v, dr)
        }
    }
    Ok(true)
}
/// Fin de `[[Set]]` quand le receveur est un proxy ou un tableau typé : sa propriété propre est lue puis
/// (re)définie par les mêmes chemins que `Object.defineProperty`.
pub fn poser_sur(m: &mut Vm, recu: V, c: R, v: V) -> Res {
    if !m.t.est_objet(recu) {
        m.refus = true;
        return Err(m.erreur("TypeError: Cannot set property on a primitive value"));
    }
    let avant = descripteur(m, recu, c)?;
    if avant.is_some_and(|x| x.1 & (LECTURE | ACCES) != 0) {
        m.refus = true;
        return Err(m.erreur("TypeError: Cannot assign to read only property"));
    }
    let d = m.objet();
    let n = m.nom("value");
    m.definir(d, n, v, 0);
    if avant.is_none() {
        for n in ["writable", "enumerable", "configurable"] {
            let n = m.nom(n);
            m.definir(d, n, VRAI, 0);
        }
    }
    if !poser_desc(m, recu, c, d)? {
        m.refus = true;
        return Err(m.erreur("TypeError: Cannot define property"));
    }
    Ok(INDEF)
}
/// Pose un accesseur en gardant l'autre moitié s'il en existait un.
pub fn def_accesseur(m: &mut Vm, o: R, c: R, (g, s): (V, V), dr: u32) {
    let f = m.t.l(o, 1);
    let avant = m.case(f, c).filter(|x| x & ACCES != 0).map(|x| m.lire_case(o, m.lignes(f), x & CASE));
    let (og, os) = avant.map_or((INDEF, INDEF), |p| (m.t.l(p, 2), m.t.l(p, 3)));
    let p = vals_de(m, &[if g == INDEF { og } else { g }, if s == INDEF { os } else { s }]);
    if m.t.l(o, 0) & GLOBAL != 0 && m.t.sorte(c) != k::SYM {
        let n = m.rust(c);
        let i = m.index(&n);
        m.t.e(m.glob_de(o), 2 + i as usize, TROU);
    }
    m.redefinir(o, c, p, dr | ACCES);
}

// ---- opérateurs ----
pub fn dans(m: &mut Vm, o: V, x: V) -> Rs<bool> {
    if !m.t.est_objet(o) {
        let s = m.rust(o);
        return Err(m.erreur(&format!("TypeError: Cannot use 'in' operator to search for a key in {s}")));
    }
    let x = m.cle(x)?;
    let mut o = o;
    while est_ref(o) && o != 0 {
        if m.t.sorte(o) == k::PROXY && !m.prive(x) {
            let (c, g, f) = piege(m, o, "has")?;
            if let Some(f) = f {
                let r = m.appeler(f, g, &[c, x])?;
                if m.vrai(r) {
                    return Ok(true);
                }
                if let Some(t) = descripteur(m, c, x)? {
                    if t.1 & FIXE != 0 || !extensible(m, c)? {
                        return Err(refuse_proxy(m, "has"));
                    }
                }
                return Ok(false);
            }
            o = c;
            continue;
        }
        if m.a_propre(o, x) {
            return Ok(true);
        }
        if m.t.est(o, k::VUE) && m.t.l(o, 6) != vues::DATAVIEW && vues::numerique(m, x).is_some() {
            return Ok(false);
        }
        o = m.t.l(m.t.l(o, 1), 1);
    }
    Ok(false)
}
/// `delete o[x]`
pub fn effacer(m: &mut Vm, o: V, x: V) -> Rs<bool> {
    if matches!(o, INDEF | NUL) {
        return Err(m.erreur("TypeError: Cannot convert undefined or null to object"));
    }
    if !m.t.est_objet(o) {
        return Ok(true);
    }
    let x = m.cle(x)?;
    if m.t.est(o, k::PROXY) {
        let (c, g, f) = piege(m, o, "deleteProperty")?;
        return match f {
            Some(f) => {
                let r = m.appeler(f, g, &[c, x])?;
                if !m.vrai(r) {
                    return Ok(false);
                }
                if let Some(t) = descripteur(m, c, x)? {
                    if t.1 & FIXE != 0 || !extensible(m, c)? {
                        return Err(refuse_proxy(m, "deleteProperty"));
                    }
                }
                Ok(true)
            }
            None => effacer(m, c, x),
        };
    }
    if m.t.est(o, k::FON) && (x == m.rac[rac::A_NAME] || x == m.rac[rac::A_LENGTH]) {
        m.poser_nom_longueur(o);
    }
    if m.t.est(o, k::TAB) {
        if (x == m.rac[rac::A_LENGTH] && m.t.l(o, 0) & ARGS == 0) || (m.t.l(o, 0) & FIGE != 0 && m.a_propre(o, x)) {
            return Ok(false);
        }
        if let Some(i) = m.indice(x).filter(|_| m.t.l(o, 0) & PERCE == 0 || m.case(m.t.l(o, 1), x).is_none()) {
            if m.el(o, i) != TROU {
                m.mettre_el(o, i, TROU);
            }
            return Ok(true);
        }
    }
    Ok(m.supprimer(o, x))
}
pub fn instance_de(m: &mut Vm, o: V, f: V) -> Rs<bool> {
    if !m.t.est_objet(f) {
        return Err(m.erreur("TypeError: Right-hand side of 'instanceof' is not callable"));
    }
    let h = m.lire(f, m.rac[rac::S_INST])?;
    if !matches!(h, INDEF | NUL) && h != m.rac[rac::INSTANCE_ORDINAIRE] {
        let r = m.appeler(h, f, &[o])?;
        return Ok(m.vrai(r));
    }
    if !m.appelable(f) {
        return Err(m.erreur("TypeError: Right-hand side of 'instanceof' is not callable"));
    }
    ordinaire(m, o, f)
}
/// `Function.prototype[Symbol.hasInstance]`
pub fn instance_ordinaire(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (f, o) = (m.pl(b), a(m, b, n, 0));
    if !m.appelable(f) {
        return Ok(FAUX);
    }
    Ok(bool_v(ordinaire(m, o, f)?))
}
fn ordinaire(m: &mut Vm, o: V, f: V) -> Rs<bool> {
    if m.t.est(f, k::FON) && est_ent(m.t.l(f, 3)) {
        let d = m.t.l(f, 4);
        if val_ent(m.t.l(f, 3)) as u32 == numero("\0liee") {
            return instance_de(m, o, m.t.l(d, 2));
        }
    }
    if !m.t.est_objet(o) {
        return Ok(false);
    }
    let p = m.lire(f, m.rac[rac::A_PROTOTYPE])?;
    if !m.t.est_objet(p) {
        return Err(m.erreur("TypeError: Function has non-object prototype in instanceof check"));
    }
    let mut o = proto_vu(m, o)?;
    while est_ref(o) && o != 0 {
        if o == p {
            return Ok(true);
        }
        o = proto_vu(m, o)?;
    }
    Ok(false)
}
/// Prototype, en passant par le piège d'un Proxy.
fn proto_vu(m: &mut Vm, o: V) -> Rs<V> {
    if m.t.est(o, k::PROXY) {
        let (c, g, f) = piege(m, o, "getPrototypeOf")?;
        return match f {
            Some(f) => {
                let p = m.appeler(f, g, &[c])?;
                if p != NUL && !m.t.est_objet(p) {
                    return Err(refuse_proxy(m, "getPrototypeOf"));
                }
                if !extensible(m, c)? && proto_vu(m, c)? != p {
                    return Err(refuse_proxy(m, "getPrototypeOf"));
                }
                Ok(p)
            }
            None => proto_vu(m, c),
        };
    }
    Ok(m.proto_de(o))
}

// ---- itérateurs ----
// Parcours interne : VALS [genre, source, table, rang].
// Genres : 0 valeurs, 1 indices, 2 entrées d'un tableau ; 3 entrées, 4 clés, 5 valeurs d'une Map ; 6 texte ; 7 entrées d'un Set.
fn pas(m: &mut Vm, c: R) -> Rs<Result<V, V>> {
    let (g, s) = (val_ent(m.t.l(c, 2)), m.t.l(c, 3));
    if (3..=5).contains(&g) || g == 7 {
        // Un parcours épuisé le reste, même si la collection grandit ensuite.
        if s == INDEF {
            return Ok(Err(INDEF));
        }
        let Some((x, v)) = map_avance(m, c) else {
            m.t.e(c, 3, INDEF);
            return Ok(Err(INDEF));
        };
        return Ok(Ok(match g {
            4 => x,
            5 => v,
            _ => paire(m, x, v),
        }));
    }
    let i = val_ent(m.t.l(c, 5)) as u32;
    if s == INDEF {
        return Ok(Err(INDEF));
    }
    if g == 6 {
        if i >= m.t.l(s, 1) {
            return Ok(Err(INDEF));
        }
        let s = m.t.plat(s);
        let n = if m.t.sorte(s) == k::T16 && i + 1 < m.t.l(s, 1) && (0xd800..0xdc00).contains(&m.t.uni(s)[i as usize]) && (0xdc00..0xe000).contains(&m.t.uni(s)[i as usize + 1]) { 2 } else { 1 };
        m.t.e(c, 5, ent((i + n) as i32));
        return Ok(Ok(if n == 1 { m.caractere(s, i) } else { crate::natif::sous_texte(m, s, i, i + 2) }));
    }
    let n = if m.t.est(s, k::TAB) && m.t.l(s, 5) & LONGUEUR_PROPRE == 0 {
        m.t.l(s, 4)
    } else if m.t.est(s, k::VUE) {
        vues::longueur(m, s).ok_or_else(|| m.erreur("TypeError: TypedArray is detached or out of bounds"))?
    } else {
        let l = m.lire(s, m.rac[rac::A_LENGTH])?;
        m.num(l)? as u32
    };
    if i >= n {
        m.t.e(c, 3, INDEF);
        return Ok(Err(INDEF));
    }
    m.t.e(c, 5, ent(i as i32 + 1));
    if g == 1 {
        return Ok(Ok(ent(i as i32)));
    }
    let v = indice_de(m, s, i)?;
    Ok(Ok(if g == 2 { paire(m, ent(i as i32), v) } else { v }))
}
fn paire(m: &mut Vm, x: V, y: V) -> R {
    let t = m.tableau(2);
    m.pousser(t, x);
    m.pousser(t, y);
    t
}
fn indice_de(m: &mut Vm, o: V, i: u32) -> Res {
    if m.simple(o) {
        let v = m.el(o, i);
        return Ok(if v == TROU { INDEF } else { v });
    }
    let c = m.txt_ent(i as i32);
    let c = m.t.atome(c);
    m.lire(o, c)
}
/// (source, position) : position entière pour un parcours interne, sinon la méthode `next`.
pub fn iterer(m: &mut Vm, o: V) -> Rs<(V, V)> {
    if m.t.est_texte(o) {
        return Ok((vals_de(m, &[ent(6), o, 0, ent(0)]), ent(0)));
    }
    if matches!(o, INDEF | NUL) {
        let s = m.rust(o);
        return Err(m.erreur(&format!("TypeError: {s} is not iterable")));
    }
    let f = m.lire(o, m.rac[rac::S_ITER])?;
    if f == m.rac[rac::ITER_TAB] && m.simple(o) {
        return Ok((o, ent(0)));
    }
    if m.t.est(o, k::MAP) && (f == m.rac[rac::ITER_MAP] && m.t.l(o, 0) & ENSEMBLE == 0 || f == m.rac[rac::ITER_SET] && m.t.l(o, 0) & ENSEMBLE != 0) {
        let g = if f == m.rac[rac::ITER_MAP] { 3 } else { 4 };
        let tb = m.t.l(o, 3);
        return Ok((vals_de(m, &[ent(g), o, tb, ent(0)]), ent(0)));
    }
    if !m.appelable(f) {
        let s = if m.t.est_objet(o) { "object".into() } else { m.rust(o) };
        return Err(m.erreur(&format!("TypeError: {s} is not iterable")));
    }
    let x = m.appeler(f, o, &[])?;
    if !m.t.est_objet(x) {
        return Err(m.erreur("TypeError: Result of the Symbol.iterator method is not an object"));
    }
    if let Some(c) = parcours(m, x) {
        return Ok((c, ent(0)));
    }
    let n = m.lire(x, m.rac[rac::A_NEXT])?;
    // Un entier marque le parcours direct : un `next` qui en est un n'est qu'une valeur inappelable.
    Ok((x, if est_ent(n) { INDEF } else { n }))
}
fn parcours(m: &mut Vm, x: V) -> Option<R> {
    if !m.t.est(x, k::OBJ) {
        return None;
    }
    m.propre(x, m.rac[rac::S_INTERNE]).filter(|&c| m.t.est(c, k::VALS) && m.t.l(c, 1) == 4 && est_ent(m.t.l(c, 2)))
}
/// `Ok(Ok(v))` : valeur ; `Ok(Err(v))` : fini.
pub fn iter_suivant(m: &mut Vm, o: V, n: &mut V) -> Rs<Result<V, V>> {
    if est_ent(*n) {
        if m.t.est(o, k::TAB) {
            let i = val_ent(*n);
            if m.t.l(o, 5) & LONGUEUR_PROPRE != 0 {
                // `arguments` dont la longueur a été changée : elle fait foi.
                let l = m.lire(o, m.rac[rac::A_LENGTH])?;
                if i as f64 >= m.num(l)? {
                    return Ok(Err(INDEF));
                }
                *n = ent(i + 1);
                return Ok(Ok(m.lire_el(o, ent(i))?));
            }
            if i as u32 >= m.t.l(o, 4) {
                return Ok(Err(INDEF));
            }
            *n = ent(i + 1);
            let v = m.el(o, i as u32);
            return Ok(Ok(if v == TROU { INDEF } else { v }));
        }
        return pas(m, o);
    }
    if *n == FAUX {
        return Ok(Err(INDEF));
    }
    let r = m.appeler(*n, o, &[])?;
    if !m.t.est_objet(r) {
        let s = m.rust(r);
        return Err(m.erreur(&format!("TypeError: Iterator result {s} is not an object")));
    }
    let f = m.lire(r, m.rac[rac::A_DONE])?;
    let v = m.lire(r, m.rac[rac::A_VALUE])?;
    Ok(if m.vrai(f) { Err(v) } else { Ok(v) })
}
/// `yield*` : { value, done } de l'itérateur intérieur.
pub fn delegue(m: &mut Vm, o: V, n: V, v: V) -> Res {
    if !est_ent(n) {
        let r = m.appeler(n, o, &[v])?;
        return if m.t.est_objet(r) { Ok(r) } else { Err(m.erreur("TypeError: Iterator result is not an object")) };
    }
    let mut n = n;
    let r = iter_suivant(m, o, &mut n)?;
    Ok(match r {
        Ok(v) => m.resultat(v, false),
        Err(v) => m.resultat(v, true),
    })
}
/// `e` : exception reçue pendant `yield*`, ou retour forcé.
pub fn delegue_erreur(m: &mut Vm, o: V, n: V, e: V, asynchrone: bool) -> Res {
    let retour = e == m.rac[rac::SENT];
    let relancer = |m: &mut Vm| {
        m.rac[rac::LEVE] = e;
        Err(())
    };
    if est_ent(n) {
        return relancer(m);
    }
    let v = m.rac[rac::SENT_V];
    let f = m.lire_nom(o, if retour { "return" } else { "throw" })?;
    if matches!(f, INDEF | NUL) {
        if retour {
            return relancer(m);
        }
        let f = m.lire(o, m.rac[rac::A_RETURN])?;
        if !matches!(f, INDEF | NUL) {
            m.appeler(f, o, &[])?;
        }
        return Err(m.erreur("TypeError: The iterator does not provide a 'throw' method"));
    }
    let r = m.appeler(f, o, &[if retour { v } else { e }])?;
    // Asynchrone : `r` est attendu puis examiné par le code appelant.
    if asynchrone {
        return Ok(r);
    }
    if !m.t.est_objet(r) {
        return Err(m.erreur("TypeError: Iterator result is not an object"));
    }
    if retour {
        let f = m.lire(r, m.rac[rac::A_DONE])?;
        if m.vrai(f) {
            m.rac[rac::SENT_V] = m.lire(r, m.rac[rac::A_VALUE])?;
            return relancer(m);
        }
    }
    Ok(r)
}
/// Contenu d'un objet qui a `length` et des indices.
pub fn en_tableau(m: &mut Vm, o: V) -> Res {
    if m.simple(o) {
        return Ok(o);
    }
    if !m.t.est_objet(o) {
        return Err(m.erreur("TypeError: CreateListFromArrayLike called on non-object"));
    }
    let l = m.lire(o, m.rac[rac::A_LENGTH])?;
    let n = m.num(l)?;
    let t = m.tableau(0);
    for i in 0..if n > 0.0 { n.min(4e9) as u32 } else { 0 } {
        let v = indice_de(m, o, i)?;
        m.pousser(t, v);
    }
    Ok(t)
}
/// `Array.from` sans fonction : itérable, sinon objet à longueur.
pub fn tableau_de(m: &mut Vm, x: V) -> Res {
    if matches!(x, INDEF | NUL) {
        return Err(m.erreur("TypeError: object is not iterable"));
    }
    let f = m.lire(x, m.rac[rac::S_ITER])?;
    if matches!(f, INDEF | NUL) {
        return if m.t.est_objet(x) { en_tableau(m, x) } else { Ok(m.tableau(0)) };
    }
    let t = m.tableau(0);
    etaler(m, t, x)?;
    Ok(t)
}
/// N.iterateur(prototype, genre, source)
pub fn iterateur(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (p, g, s) = (a(m, b, n, 0), a(m, b, n, 1), a(m, b, n, 2));
    let map = (3..=5).contains(&val_ent(g)) || g == ent(7) || g == ent(8);
    // Le genre 8 désigne les valeurs d'un `Set`, parcourues comme des clés.
    let ensemble = g == ent(7) || g == ent(8);
    let g = if g == ent(8) { ent(4) } else { g };
    if map && !crate::natif::est_collection(m, s, ensemble) {
        return Err(m.erreur("TypeError: Method called on incompatible receiver"));
    }
    let s = if g == ent(6) {
        m.txt(s)?
    } else if !map && !m.t.est_objet(s) {
        if matches!(s, INDEF | NUL) {
            return Err(m.erreur("TypeError: Cannot convert undefined or null to object"));
        }
        emballer(m, s)
    } else {
        s
    };
    let tb = if map { m.t.l(s, 3) } else { 0 };
    let c = vals_de(m, &[g, s, tb, ent(0)]);
    let f = m.forme_racine(p, 1);
    let o = m.objet_de(f);
    m.definir(o, m.rac[rac::S_INTERNE], c, CACHEE);
    Ok(o)
}
/// N.suivant(itérateur) : { value, done }
pub fn suivant(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let x = a(m, b, n, 0);
    let Some(c) = parcours(m, x) else { return Err(m.erreur("TypeError: next method called on incompatible receiver")) };
    let r = pas(m, c)?;
    Ok(match r {
        Ok(v) => m.resultat(v, false),
        Err(v) => m.resultat(v, true),
    })
}
/// N.iterable(o) : son contenu dans un tableau neuf.
pub fn iter_js(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let x = a(m, b, n, 0);
    let t = m.tableau(0);
    etaler(m, t, x)?;
    Ok(t)
}

// ---- Object ----
pub fn emballer(m: &mut Vm, v: V) -> R {
    let p = m.proto_de(v);
    let f = m.forme_racine(p, 2);
    let o = m.objet_de(f);
    m.definir(o, m.rac[rac::S_INTERNE], v, CACHEE);
    if m.t.est_texte(v) {
        m.definir(o, m.rac[rac::A_LENGTH], ent(m.t.l(v, 1) as i32), CACHEE | LECTURE | FIXE);
        let h = m.t.l(o, 0);
        m.t.e(o, 0, h | EMBALLE);
    }
    o
}
pub fn ctor(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let o = a(m, b, n, 0);
    Ok(if m.t.est_objet(o) { o } else if matches!(o, INDEF | NUL) { m.objet() } else { emballer(m, o) })
}
fn non_nul(m: &mut Vm, o: V) -> Rs<()> {
    if matches!(o, INDEF | NUL) { Err(m.erreur("TypeError: Cannot convert undefined or null to object")) } else { Ok(()) }
}
fn vers_objet(m: &mut Vm, o: V) -> Res {
    non_nul(m, o)?;
    Ok(if m.t.est_objet(o) { o } else { emballer(m, o) })
}
/// `Object.prototype.valueOf`
pub fn en_objet(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    let o = m.pl(b);
    vers_objet(m, o)
}
/// `N.cle(v)` : `ToPropertyKey`.
pub fn en_cle(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let v = a(m, b, n, 0);
    m.cle(v)
}
fn liste(m: &mut Vm, l: &[V]) -> R {
    let t = m.tableau(l.len() as u32);
    l.iter().for_each(|&c| m.pousser(t, c));
    t
}
pub fn keys(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let o = a(m, b, n, 0);
    if m.t.est(o, k::OBJ) && m.t.l(o, 0) & GLOBAL == 0 {
        // La liste des clés est propre à la forme : on en donne une copie.
        let l = m.cles(m.t.l(o, 1));
        let c = m.t.l(l, 1);
        let t = m.tableau(c);
        (0..c as usize).for_each(|i| m.pousser(t, m.t.l(l, 2 + i)));
        return Ok(t);
    }
    non_nul(m, o)?;
    let l = cles_de(m, o, false)?;
    Ok(liste(m, &l))
}
/// Clés textuelles puis, une à une, celles qui sont encore propres et énumérables au moment de les lire
/// (un accesseur peut en retirer en route).
fn parcourir(m: &mut Vm, o: V, mut f: impl FnMut(&mut Vm, R, V)) -> Rs<()> {
    let cles = if m.t.est(o, k::PROXY) { cles_propres(m, o)? } else { lister(m, o).into_iter().map(|x| x.0).collect() };
    for c in cles {
        if m.t.sorte(c) != k::SYM && descripteur(m, o, c)?.is_some_and(|d| d.1 & CACHEE == 0) {
            let v = m.lire(o, c)?;
            f(m, c, v);
        }
    }
    Ok(())
}
pub fn values(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let o = a(m, b, n, 0);
    let o = vers_objet(m, o)?;
    let t = m.tableau(0);
    parcourir(m, o, |m, _, v| m.pousser(t, v))?;
    Ok(t)
}
pub fn entries(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let o = a(m, b, n, 0);
    let o = vers_objet(m, o)?;
    let t = m.tableau(0);
    parcourir(m, o, |m, c, v| {
        let v = paire(m, c, v);
        m.pousser(t, v);
    })?;
    Ok(t)
}
pub fn noms(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let o = a(m, b, n, 0);
    non_nul(m, o)?;
    let l: Vec<R> = cles_propres(m, o)?.into_iter().filter(|&c| m.t.sorte(c) != k::SYM).collect();
    Ok(liste(m, &l))
}
pub fn symboles(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let o = a(m, b, n, 0);
    non_nul(m, o)?;
    let l: Vec<R> = cles_propres(m, o)?.into_iter().filter(|&c| m.t.sorte(c) == k::SYM).collect();
    Ok(liste(m, &l))
}
pub fn own_keys(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let o = cible(m, b, n)?;
    let l = cles_propres(m, o)?;
    Ok(liste(m, &l))
}
/// `SameValue` : distingue `0` de `-0`, et `NaN` est égal à lui-même.
pub fn meme_valeur(m: &mut Vm, x: V, y: V) -> bool {
    if x == y {
        return true;
    }
    if let (Some(p), Some(q)) = (m.reel_de(x), m.reel_de(y)) {
        return p.to_bits() == q.to_bits() || (p.is_nan() && q.is_nan());
    }
    m.strict(x, y)
}
pub fn is(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (x, y) = (a(m, b, n, 0), a(m, b, n, 1));
    Ok(bool_v(meme_valeur(m, x, y)))
}
pub fn assign(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let o = a(m, b, n, 0);
    let o = vers_objet(m, o)?;
    for i in 1..n {
        let x = m.pl(b + 1 + i);
        if !matches!(x, INDEF | NUL) {
            let x = vers_objet(m, x)?;
            copier_props(m, o, x)?;
        }
    }
    Ok(o)
}
fn proto_valide(m: &mut Vm, p: V) -> Rs<()> {
    if p == NUL || m.t.est_objet(p) { Ok(()) } else { Err(m.erreur("TypeError: Object prototype may only be an Object or null")) }
}
pub fn create(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (p, d) = (a(m, b, n, 0), a(m, b, n, 1));
    proto_valide(m, p)?;
    let f = m.forme_racine(p, 4);
    let o = m.objet_de(f);
    if d != INDEF {
        // Comme `defineProperties` : tous les descripteurs sont lus avant que le premier soit posé.
        let d = vers_objet(m, d)?;
        let mut lus = vec![];
        for c in cles_enum(m, d)? {
            let x = m.lire(d, c)?;
            lus.push((c, normaliser(m, x)?));
        }
        for (c, x) in lus {
            poser_desc(m, o, c, x)?;
        }
    }
    Ok(o)
}
pub fn get_proto(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let o = a(m, b, n, 0);
    non_nul(m, o)?;
    proto_vu(m, o)
}
fn nouveau_proto(m: &mut Vm, o: V, p: V) -> Rs<bool> {
    proto_valide(m, p)?;
    if m.t.est(o, k::PROXY) {
        let (c, g, f) = piege(m, o, "setPrototypeOf")?;
        return match f {
            Some(f) => {
                let r = m.appeler(f, g, &[c, p])?;
                if !m.vrai(r) {
                    return Ok(false);
                }
                if !extensible(m, c)? && proto_vu(m, c)? != p {
                    return Err(refuse_proxy(m, "setPrototypeOf"));
                }
                Ok(true)
            }
            None => nouveau_proto(m, c, p),
        };
    }
    if !m.t.est_objet(o) || m.proto_de(o) == p {
        return Ok(true);
    }
    // Le prototype d'`Object.prototype` ne change pas.
    if m.t.l(o, 0) & INEXT != 0 || o == m.rac[rac::P_OBJ] {
        return Ok(false);
    }
    // La recherche d'un cycle s'arrête à un Proxy, dont le prototype est calculé.
    let mut x = p;
    while est_ref(x) && x != 0 && !m.t.est(x, k::PROXY) {
        if x == o {
            return Ok(false);
        }
        x = m.proto_de(x);
    }
    m.changer_proto(o, p);
    Ok(true)
}
pub fn set_proto(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (o, p) = (a(m, b, n, 0), a(m, b, n, 1));
    non_nul(m, o)?;
    if !nouveau_proto(m, o, p)? {
        return Err(m.erreur("TypeError: #<Object> is not extensible"));
    }
    Ok(o)
}
pub fn r_set_proto(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (o, p) = (cible(m, b, n)?, a(m, b, n, 1));
    Ok(bool_v(nouveau_proto(m, o, p)?))
}
pub fn descriptor(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (o, c) = (a(m, b, n, 0), a(m, b, n, 1));
    non_nul(m, o)?;
    let c = m.cle(c)?;
    let Some((v, dr)) = descripteur(m, o, c)? else { return Ok(INDEF) };
    let r = m.objet();
    let mut p = |n: &str, v: V| {
        let c = m.nom(n);
        m.definir(r, c, v, 0);
    };
    if dr & ACCES != 0 {
        let (g, s) = (m.t.l(v, 2), m.t.l(v, 3));
        let mut p = |n: &str, v: V| {
            let c = m.nom(n);
            m.definir(r, c, v, 0);
        };
        p("get", g);
        p("set", s);
        p("enumerable", bool_v(dr & CACHEE == 0));
        p("configurable", bool_v(dr & FIXE == 0));
        return Ok(r);
    }
    p("value", v);
    p("writable", bool_v(dr & LECTURE == 0));
    p("enumerable", bool_v(dr & CACHEE == 0));
    p("configurable", bool_v(dr & FIXE == 0));
    Ok(r)
}
pub fn define(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (o, c, d) = (a(m, b, n, 0), a(m, b, n, 1), a(m, b, n, 2));
    if !m.t.est_objet(o) {
        return Err(m.erreur("TypeError: Object.defineProperty called on non-object"));
    }
    let c = m.cle(c)?;
    if !poser_desc(m, o, c, d)? {
        let s = m.rust(c);
        return Err(m.erreur(&format!("TypeError: Cannot redefine property: {s}")));
    }
    Ok(o)
}
pub fn r_define(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (o, c, d) = (cible(m, b, n)?, a(m, b, n, 1), a(m, b, n, 2));
    let c = m.cle(c)?;
    Ok(bool_v(poser_desc(m, o, c, d)?))
}
fn bloquer(m: &mut Vm, b: u32, n: u32, niveau: u8) -> Res {
    let o = a(m, b, n, 0);
    let x = o;
    if m.t.est(x, k::PROXY) {
        if !empecher(m, x)? {
            return Err(m.erreur("TypeError: 'preventExtensions' on proxy: trap returned falsish"));
        }
        if niveau > 0 {
            for c in cles_propres(m, x)? {
                let ecrit = niveau == 2 && descripteur(m, x, c)?.is_some_and(|d| d.1 & ACCES == 0);
                let d = m.objet();
                let k = m.nom("configurable");
                m.definir(d, k, FAUX, 0);
                if ecrit {
                    let k = m.nom("writable");
                    m.definir(d, k, FAUX, 0);
                }
                if !poser_desc(m, x, c, d)? {
                    return Err(m.erreur("TypeError: 'defineProperty' on proxy: trap returned falsish"));
                }
            }
        }
        return Ok(o);
    }
    if !m.t.est_objet(x) {
        return Ok(o);
    }
    if m.t.est(x, k::VUE) && m.t.l(x, 6) != vues::DATAVIEW {
        if vues::variable(m, x) {
            return Err(m.erreur("TypeError: Cannot prevent extensions of a resizable-buffer backed TypedArray"));
        }
        if niveau > 0 && vues::longueur(m, x).unwrap_or(0) > 0 {
            return Err(m.erreur("TypeError: Cannot freeze or seal array buffer views with elements"));
        }
    }
    // `name` et `length` d'une fonction n'existent qu'à la demande : les poser avant de les verrouiller.
    if niveau > 0 && m.t.est(x, k::FON) {
        m.poser_nom_longueur(x);
        // De même `prototype`, gardé à part tant que ses droits sont ceux d'origine.
        let c = m.rac[rac::A_PROTOTYPE];
        if let Some((v, dr)) = descripteur(m, x, c)? {
            if m.speciale(x, c).is_some() {
                m.redefinir(x, c, v, dr | FIXE | if niveau == 2 { LECTURE } else { 0 });
            }
        }
    }
    // Scellé ou gelé, un objet `arguments` doit verrouiller aussi sa longueur.
    if niveau > 0 && m.t.sorte(x) == k::TAB && m.t.l(x, 0) & ARGS != 0 {
        m.detacher(x);
    }
    let h = m.t.l(x, 0);
    m.t.e(x, 0, h | INEXT | if niveau == 2 && m.t.sorte(x) == k::TAB { FIGE } else { 0 });
    if m.t.sorte(x) == k::FON {
        m.poser_nom_longueur(x);
    }
    if niveau > 0 {
        let sy = m.rac[rac::S_INTERNE];
        m.refaire(x, |c, d| if c == sy { d } else { d | FIXE | if niveau == 2 && d & ACCES == 0 { LECTURE } else { 0 } });
    }
    Ok(o)
}
pub fn freeze(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    bloquer(m, b, n, 2)
}
pub fn seal(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    bloquer(m, b, n, 1)
}
pub fn prevent(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    bloquer(m, b, n, 0)
}
/// `[[PreventExtensions]]` : faux si le piège refuse.
fn empecher(m: &mut Vm, o: V) -> Rs<bool> {
    if m.t.est(o, k::PROXY) {
        let (c, g, f) = piege(m, o, "preventExtensions")?;
        let Some(f) = f else { return empecher(m, c) };
        let r = m.appeler(f, g, &[c])?;
        if !m.vrai(r) {
            return Ok(false);
        }
        if extensible(m, c)? {
            return Err(m.erreur("TypeError: 'preventExtensions' on proxy: trap returned truish but the target is extensible"));
        }
        return Ok(true);
    }
    let h = m.t.l(o, 0);
    if m.t.est(o, k::VUE) && m.t.l(o, 6) != vues::DATAVIEW && vues::variable(m, o) {
        return Err(m.erreur("TypeError: Cannot prevent extensions of a resizable-buffer backed TypedArray"));
    }
    m.t.e(o, 0, h | INEXT);
    if m.t.sorte(o) == k::FON {
        m.poser_nom_longueur(o);
    }
    Ok(true)
}
/// `[[IsExtensible]]`.
fn extensible(m: &mut Vm, o: V) -> Rs<bool> {
    if m.t.est(o, k::PROXY) {
        let (c, g, f) = piege(m, o, "isExtensible")?;
        let Some(f) = f else { return extensible(m, c) };
        let r = m.appeler(f, g, &[c])?;
        let (r, x) = (m.vrai(r), extensible(m, c)?);
        if r != x {
            return Err(m.erreur("TypeError: 'isExtensible' on proxy: trap result does not reflect extensibility of the target"));
        }
        return Ok(x);
    }
    Ok(m.t.l(o, 0) & INEXT == 0)
}
pub fn r_prevent(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let o = cible(m, b, n)?;
    if m.t.est(o, k::PROXY) {
        return empecher(m, o).map(bool_v);
    }
    bloquer(m, b, n, 0)?;
    Ok(VRAI)
}
fn bloque(m: &mut Vm, b: u32, n: u32, niveau: u8) -> Res {
    let o = a(m, b, n, 0);
    if !m.t.est_objet(o) {
        return Ok(VRAI);
    }
    if m.t.est(o, k::PROXY) {
        if extensible(m, o)? {
            return Ok(FAUX);
        }
        if niveau == 0 {
            return Ok(VRAI);
        }
        for c in cles_propres(m, o)? {
            if descripteur(m, o, c)?.is_some_and(|(_, d)| d & FIXE == 0 || (niveau == 2 && d & (LECTURE | ACCES) == 0)) {
                return Ok(FAUX);
            }
        }
        return Ok(VRAI);
    }
    let h = m.t.l(o, 0);
    if h & INEXT == 0 {
        return Ok(FAUX);
    }
    if niveau == 0 {
        return Ok(VRAI);
    }
    let longueur = m.rac[rac::A_LENGTH];
    let tab = m.t.est(o, k::TAB);
    Ok(bool_v(lister(m, o).into_iter().all(|(c, d)| (tab && c == longueur) || (d & FIXE != 0 && (niveau == 1 || d & (LECTURE | ACCES) != 0)))))
}
pub fn is_frozen(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    bloque(m, b, n, 2)
}
pub fn is_sealed(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    bloque(m, b, n, 1)
}
pub fn r_is_extensible(m: &mut Vm, b: u32, n: u32, c: bool) -> Res {
    cible(m, b, n)?;
    is_extensible(m, b, n, c)
}
pub fn is_extensible(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let r = bloque(m, b, n, 0)?;
    Ok(bool_v(r == FAUX))
}
fn propre(m: &mut Vm, o: V, c: V) -> Res {
    non_nul(m, o)?;
    let c = m.cle(c)?;
    if m.t.est(o, k::PROXY) {
        return Ok(bool_v(descripteur(m, o, c)?.is_some()));
    }
    Ok(bool_v(m.a_propre(o, c)))
}
pub fn has_own(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (o, c) = (a(m, b, n, 0), a(m, b, n, 1));
    propre(m, o, c)
}
pub fn has_own_(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (o, c) = (m.pl(b), a(m, b, n, 0));
    // La clé est convertie avant que `this` soit examiné.
    let c = m.cle(c)?;
    propre(m, o, c)
}
pub fn enumerable(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (o, c) = (m.pl(b), a(m, b, n, 0));
    let c = m.cle(c)?;
    let o = vers_objet(m, o)?;
    Ok(bool_v(descripteur(m, o, c)?.is_some_and(|d| d.1 & CACHEE == 0)))
}
pub fn est_proto(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (p, mut o) = (m.pl(b), a(m, b, n, 0));
    if !m.t.est_objet(o) {
        return Ok(FAUX);
    }
    let p = vers_objet(m, p)?;
    loop {
        o = proto_vu(m, o)?;
        if !est_ref(o) || o == 0 {
            return Ok(FAUX);
        }
        if o == p {
            return Ok(VRAI);
        }
    }
}
pub fn to_string(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    let o = m.pl(b);
    let mut s = match o {
        INDEF => "Undefined",
        NUL => "Null",
        VRAI | FAUX => "Boolean",
        _ if est_ent(o) || m.t.est(o, k::NUM) => "Number",
        _ if m.t.est_texte(o) => "String",
        _ if m.appelable(o) => "Function",
        _ => "Object",
    }
    .to_string();
    if !matches!(o, INDEF | NUL) {
        let mut p = o;
        while m.t.est(p, k::PROXY) {
            p = m.t.l(p, 3);
        }
        if m.t.est(p, k::TAB) {
            s = if m.t.l(p, 0) & ARGS != 0 { "Arguments" } else { "Array" }.into();
        } else if m.t.est(p, k::OBJ) && ![rac::P_ERR, rac::P_DATE, rac::P_REGEX].iter().any(|&i| m.rac[i] == p) && !(0..6).any(|i| m.rac[rac::P_ERRS + i] == p) {
            // Les prototypes eux-mêmes ne sont ni des erreurs, ni des dates, ni des expressions.
            while est_ref(p) && p != 0 {
                for (i, n) in [(rac::P_ERR, "Error"), (rac::P_DATE, "Date"), (rac::P_REGEX, "RegExp"), (rac::P_TXT, "String"), (rac::P_NUM, "Number"), (rac::P_BOOL, "Boolean")] {
                    if p == m.rac[i] {
                        s = n.into();
                    }
                }
                p = m.proto_de(p);
            }
        }
        let t = m.lire(o, m.rac[rac::S_TAG])?;
        if m.t.est_texte(t) {
            s = m.rust(t);
        }
    }
    Ok(m.t.texte(&format!("[object {s}]")))
}
pub fn ceci(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    Ok(ceci_simple(m, b))
}

// ---- Reflect, Proxy ----
fn cible(m: &mut Vm, b: u32, n: u32) -> Res {
    let o = a(m, b, n, 0);
    if m.t.est_objet(o) { Ok(o) } else { Err(m.erreur("TypeError: Reflect method called on non-object")) }
}
pub fn r_has(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (o, c) = (cible(m, b, n)?, a(m, b, n, 1));
    Ok(bool_v(dans(m, o, c)?))
}
pub fn r_get(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (o, c) = (cible(m, b, n)?, a(m, b, n, 1));
    let recu = if n > 2 { a(m, b, n, 2) } else { o };
    if est_ent(c) && m.t.est(o, k::TAB) {
        let v = m.el(o, val_ent(c) as u32);
        if v != TROU {
            return Ok(v);
        }
    }
    let c = m.cle(c)?;
    let v = m.lire_(o, c)?;
    if v != MARQUE {
        return Ok(v);
    }
    if m.acces.3 == 0 {
        m.acces.1 = recu;
    } else {
        m.acces.2[2] = recu;
    }
    m.jouer()
}
pub fn r_set(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (o, c, v) = (cible(m, b, n)?, a(m, b, n, 1), a(m, b, n, 2));
    let recu = if n > 3 { a(m, b, n, 3) } else { o };
    let c = m.cle(c)?;
    // Un refus (lecture seule, objet fermé) rend faux ; ce que lève un accesseur se propage.
    match m.ecrire_(o, c, v, recu) {
        Err(()) => {
            m.rac[rac::LEVE] = 0;
            Ok(FAUX)
        }
        Ok(MARQUE) => {
            let piege = m.acces.3 == 4;
            let r = m.jouer()?;
            Ok(bool_v(!piege || m.vrai(r)))
        }
        Ok(_) => Ok(VRAI),
    }
}
pub fn r_delete(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (o, c) = (cible(m, b, n)?, a(m, b, n, 1));
    Ok(bool_v(effacer(m, o, c)?))
}
pub fn proxy_ctor(m: &mut Vm, b: u32, n: u32, neuf: bool) -> Res {
    let (c, g) = (a(m, b, n, 0), a(m, b, n, 1));
    if !neuf || !m.t.est_objet(c) || !m.t.est_objet(g) {
        return Err(m.erreur("TypeError: Cannot create proxy with a non-object as target or handler"));
    }
    let r = m.t.neuf(k::PROXY, 5);
    for (i, v) in [m.rac[rac::F_PROXY], 0, c, g].into_iter().enumerate() {
        m.t.e(r, 1 + i, v);
    }
    Ok(r)
}
pub fn revoquer(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let p = a(m, b, n, 0);
    m.t.e(p, 4, NUL);
    Ok(INDEF)
}

// ---- Function ----
pub fn bind(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let f = m.pl(b);
    if !m.appelable(f) {
        return Err(m.erreur("TypeError: Bind must be called on a function"));
    }
    let mut l = vec![f, a(m, b, n, 0)];
    l.extend((1..n).map(|i| a(m, b, n, i)));
    let d = vals_de(m, &l);
    let r = m.fonction_liee(numero("\0liee"), d);
    // Son prototype est celui de la fonction liée.
    let p = m.proto_de(f);
    if p != m.rac[rac::P_FON] {
        m.changer_proto(r, p);
    }
    // `length` : celle, propre et numérique, de la fonction liée, moins les arguments fournis.
    let l = if m.a_propre(f, m.rac[rac::A_LENGTH]) { m.lire(f, m.rac[rac::A_LENGTH])? } else { ent(0) };
    let l = match m.reel_de(l) {
        Some(x) if !x.is_nan() => (x.trunc() - n.saturating_sub(1) as f64).max(0.0),
        _ => 0.0,
    };
    let l = m.t.nombre(l);
    m.definir(r, m.rac[rac::A_LENGTH], l, CACHEE | LECTURE);
    let s = m.lire(f, m.rac[rac::A_NAME])?;
    let s = if m.t.est_texte(s) { m.rust(s) } else { String::new() };
    let s = m.t.texte(&format!("bound {s}"));
    m.definir(r, m.rac[rac::A_NAME], s, CACHEE | LECTURE);
    let h = m.t.l(r, 0);
    m.t.e(r, 0, h | POSEE);
    Ok(r)
}
pub fn fon_texte(m: &mut Vm, b: u32, _: u32, _: bool) -> Res {
    let f = m.pl(b);
    if !m.appelable(f) {
        return Err(m.erreur("TypeError: Function.prototype.toString requires that 'this' be a Function"));
    }
    let n = m.lire(f, m.rac[rac::A_NAME])?;
    let n = m.rust(n);
    let c = m.t.l(f, 3);
    let code = m.t.est(f, k::FON) && est_ref(c);
    let classe = code && val_ent(m.t.l(c, 5)) as u32 & F_CLASSE != 0;
    if code {
        if let Some(t) = m.texte_source(val_ent(m.t.l(c, 9)) as u32, val_ent(m.t.l(c, 10)) as u32) {
            let t = t.to_string();
            return Ok(m.t.texte(&t));
        }
    }
    Ok(m.t.texte(&if classe { format!("class {n} {{ }}") } else { format!("function {n}() {{ [native code] }}") }))
}
pub fn pile_ici(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let o = a(m, b, n, 0);
    let e = m.objet_erreur(m.rac[rac::P_ERR], INDEF);
    let s = m.lire(e, m.rac[rac::A_STACK])?;
    if m.t.est_objet(o) {
        m.definir(o, m.rac[rac::A_STACK], s, CACHEE);
    }
    Ok(INDEF)
}

// ---- réservées à base.js ----
/// N.mettre(o, { méthodes }) : recopiées non énumérables.
pub fn mettre(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (o, x) = (a(m, b, n, 0), a(m, b, n, 1));
    for c in cles_enum(m, x)? {
        let (v, dr) = descripteur(m, x, c)?.unwrap();
        m.redefinir(o, c, v, dr & ACCES | CACHEE);
    }
    Ok(o)
}
pub fn mettre_accesseur(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (o, c, g, s) = (a(m, b, n, 0), a(m, b, n, 1), a(m, b, n, 2), a(m, b, n, 3));
    let c = m.cle(c)?;
    def_accesseur(m, o, c, (g, s), CACHEE);
    Ok(INDEF)
}
/// N.sym(nom) : les symboles que connaît le moteur.
pub fn sym(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let v = a(m, b, n, 0);
    let s = symbole(m, v, false);
    Ok(s)
}
/// N.racine(numéro, valeur) : range ou lit un objet que l'interpréteur doit connaître.
pub fn racine(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let s = a(m, b, n, 0);
    let i = match m.rust(s).as_str() {
        "tableau" => rac::ITER_TAB,
        "ressources" => rac::RESSOURCES,
        "attentes" => rac::ATTENTES,
        "unscopables" => rac::S_UNSCOPABLES,
        "lanceur" => rac::LANCEUR,
        "map" => rac::ITER_MAP,
        "set" => rac::ITER_SET,
        "generiques" => rac::GENERIQUES,
        "agen" => rac::AIDE_AGEN,
        "gen" => rac::P_GEN,
        "agenproto" => rac::P_AGEN,
        "revivre" => rac::REVIVRE,
        "Promise" => rac::F_PROMESSE,
        "puisEspece" => rac::PUIS_ESPECE,
        "promesse" => rac::P_PROMESSE,
        "date" => rac::P_DATE,
        // Le prototype donné devient la forme des fonctions de cette sorte.
        x @ ("genfn" | "asyncfn" | "agenfn") => {
            let i = match x {
                "genfn" => rac::F_GENFN,
                "asyncfn" => rac::F_ASFN,
                _ => rac::F_AGFN,
            };
            let p = a(m, b, n, 1);
            m.rac[i] = m.forme_racine(p, 0);
            return Ok(p);
        }
        x => panic!("racine {x}"),
    };
    if n > 1 {
        m.rac[i] = m.pl(b + 2);
    }
    Ok(m.rac[i])
}
/// Table faible : une propriété cachée sur chaque clé, qui disparaît avec elle.
pub fn faible(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let o = a(m, b, n, 0);
    let s = symbole(m, INDEF, true);
    m.definir(o, m.rac[rac::S_INTERNE], s, CACHEE);
    Ok(o)
}
fn cle_faible(m: &mut Vm, b: u32, n: u32) -> Rs<R> {
    let o = a(m, b, n, 0);
    let s = if m.t.est(o, k::OBJ) { m.propre(o, m.rac[rac::S_INTERNE]) } else { None };
    s.filter(|&s| m.t.est(s, k::SYM)).ok_or_else(|| m.erreur("TypeError: Method called on incompatible receiver"))
}
/// Objet qui porte les cases cachées de `c` : lui-même, ou pour un Proxy un compagnon (sa forme à lui est commune à tous).
fn porteur(m: &mut Vm, c: R) -> R {
    if !m.t.est(c, k::PROXY) {
        return c;
    }
    if m.t.l(c, 2) == 0 {
        let o = m.objet();
        m.t.ev(c, 2, o);
    }
    m.t.l(c, 2)
}
/// N.faibleLire(table, clé) : la valeur, ou `N` si absente… rendu par un second argument.
pub fn faible_lire(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (s, c, defaut) = (cle_faible(m, b, n)?, a(m, b, n, 1), a(m, b, n, 2));
    let c = if m.t.est_objet(c) { porteur(m, c) } else { c };
    Ok(if m.t.est_objet(c) { m.propre(c, s).filter(|&v| v != TROU).unwrap_or(defaut) } else { defaut })
}
/// N.faibleMettre(table, clé[, valeur])
pub fn faible_mettre(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (s, c) = (cle_faible(m, b, n)?, a(m, b, n, 1));
    if !m.t.est_objet(c) {
        return Err(m.erreur("TypeError: Invalid value used as weak map key"));
    }
    let c = porteur(m, c);
    if n > 2 {
        m.definir(c, s, m.pl(b + 3), CACHEE);
    } else if m.propre(c, s).is_some() {
        m.definir(c, s, TROU, CACHEE);
    }
    Ok(INDEF)
}
/// N.octets(texte) : ses octets UTF-8 ; N.octets(tableau) : le texte.
pub fn octets(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let v = a(m, b, n, 0);
    if m.t.est(v, k::TAB) {
        let l: Vec<u8> = (0..m.t.l(v, 4)).map(|i| val_ent(m.el(v, i)) as u8).collect();
        return Ok(m.t.texte(&String::from_utf8_lossy(&l)));
    }
    let s = m.rust(v);
    let l: Vec<V> = s.bytes().map(|c| ent(c as i32)).collect();
    Ok(liste(m, &l))
}
/// N.coller(o, valeur) : état interne d'un objet.
pub fn coller(m: &mut Vm, b: u32, n: u32, _: bool) -> Res {
    let (o, v) = (a(m, b, n, 0), a(m, b, n, 1));
    m.definir(o, m.rac[rac::S_INTERNE], v, CACHEE);
    Ok(o)
}
