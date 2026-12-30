// Pilote : mêmes passes que React (rendu, réconciliation, complétion, comparaison des props), sans DOM.
var N = typeof LIGNES === "undefined" ? 1000 : LIGNES, LANE = 2, comptes = { rendus: 0, sautes: 0, ecritures: 0 };
function Ligne(p) { return createElement("div", { className: p.v % 7 === 0 ? "r haut" : "r" }, createElement("span", null, p.n), createElement("span", { style: { fontWeight: p.v % 2 ? 700 : 400 } }, p.v)); }
function comparerProps(fiber, avant, apres) {
  if (avant === apres) return;
  for (var k in apres) if (hasOwnProperty.call(apres, k)) {
    var a = apres[k], b = null == avant ? void 0 : avant[k];
    if (a !== b) {
      if ("children" === k) { if ("string" === typeof a || "number" === typeof a) { comptes.ecritures++; fiber.flags |= 4; } }
      else if ("style" === k) { for (var s in a) if (hasOwnProperty.call(a, s) && (!b || b[s] !== a[s])) { comptes.ecritures++; fiber.flags |= 4; } }
      else { comptes.ecritures++; fiber.flags |= 4; }
    }
  }
}
function commencer(current, fiber) {
  var enfants = null;
  if ("function" === typeof fiber.type) {
    if (null !== current && shallowEqual(current.memoizedProps, fiber.pendingProps)) { comptes.sautes++; return null; }
    comptes.rendus++; enfants = fiber.type(fiber.pendingProps);
  } else if (fiber.tag === 6) return null;
  else { enfants = fiber.pendingProps.children; if ("string" === typeof enfants || "number" === typeof enfants) enfants = null; }
  return (fiber.child = (null === current ? mount : reconcile)(fiber, null === current ? null : current.child, enfants, LANE));
}
function terminer(current, fiber) {
  if ("string" === typeof fiber.type) comparerProps(fiber, null === current ? null : current.memoizedProps, fiber.pendingProps);
  fiber.memoizedProps = fiber.pendingProps; bubbleProperties(fiber);
}
function parcourir(racine) {
  var f = racine;
  for (;;) {
    var suivant = commencer(f.alternate, f);
    if (null != suivant) { f = suivant; continue; }
    for (;;) {
      terminer(f.alternate, f); if (f === racine) return f;
      if (null !== f.sibling) { f = f.sibling; break; }
      f = f.return;
    }
  }
}
var lignes = Array.from({ length: N }, function (_, i) { return { id: i, v: i }; }), racine = new FiberNode(5, { children: [] }, null, 1); racine.type = "div"; racine.memoizedProps = racine.pendingProps;
var phases = { donnees: [], elements: [], arbre: [] };
function clic(changer) {
  var t0 = __now(); lignes = changer(lignes); var total = lignes.reduce(function (s, x) { return s + x.v; }, 0);
  var t1 = __now(); var enfants = lignes.map(function (x) { return createElement(Ligne, { key: x.id, n: "Utilisateur " + x.id, v: x.v }); });
  var t2 = __now(); racine = createWorkInProgress(racine, { children: enfants }); racine.child = racine.alternate ? racine.alternate.child : null; parcourir(racine);
  var t3 = __now(); phases.donnees.push(t1 - t0); phases.elements.push(t2 - t1); phases.arbre.push(t3 - t2); return total;
}
function tout(l) { return l.map(x => ({ ...x, v: x.v + 1 })); }
function un(l) { return l.map(x => x.id === 5 ? { ...x, v: x.v + 1 } : x); }
function inverse(l) { var r = []; for (var i = l.length - 1; i >= 0; i--) r.push(l[i]); return r; }
function empreinte() { var h = 0, f = racine.child; for (; null !== f; f = f.sibling) { h = (h * 31 + f.index + f.pendingProps.v * 7 + f.flags) | 0; for (var c = f.child; null !== c; c = c.child || c.sibling) h = (h * 33 + c.tag + c.subtreeFlags) | 0; } return h; }
function mediane(l) { var c = []; for (var i = 0; i < l.length; i++) { var j = c.length; c.push(l[i]); while (j > 0 && c[j - 1] > l[i]) { c[j] = c[j - 1]; j--; } c[j] = l[i]; } return c[c.length >> 1]; }
function serie(nom, f, n) { phases = { donnees: [], elements: [], arbre: [] }; var t = [], total; for (var i = 0; i < n; i++) { var a = __now(); total = clic(f); t.push(__now() - a); } var arr = x => Math.round(x * 100) / 100; print(nom + " " + arr(mediane(t)) + " ms (donnees " + arr(mediane(phases.donnees)) + ", elements " + arr(mediane(phases.elements)) + ", arbre " + arr(mediane(phases.arbre)) + ") total " + total + " empreinte " + empreinte() + " " + comptes.rendus + "/" + comptes.sautes + "/" + comptes.ecritures); return mediane(t); }
