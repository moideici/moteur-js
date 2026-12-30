// Fabrique react-noyau.js : de vraies fonctions de React 19 (licence MIT, Meta), extraites mot pour mot,
// entourées d'un petit pilote qui rejoue un clic sur une liste. node extraire.js <node_modules>
const fs = require('fs'), path = require('path'); const nm = process.argv[2];
const dom = fs.readFileSync(path.join(nm, 'react-dom/cjs/react-dom-client.production.js'), 'utf8'), react = fs.readFileSync(path.join(nm, 'react/cjs/react.production.js'), 'utf8');
const bloc = (src, deb) => { const i = src.indexOf(deb); if (i < 0) throw Error('absent : ' + deb); return src.slice(i, src.indexOf('\n}', i) + 2); };
const f = n => bloc(dom, 'function ' + n + '(');
const out = `/* Fonctions extraites de React ${JSON.parse(fs.readFileSync(path.join(nm, 'react/package.json'))).version}, licence MIT, (c) Meta Platforms, Inc. Pilote : ce projet. */
var REACT_ELEMENT_TYPE = Symbol.for("react.transitional.element"), REACT_PORTAL_TYPE = Symbol.for("react.portal"), REACT_FRAGMENT_TYPE = Symbol.for("react.fragment"), REACT_LAZY_TYPE = Symbol.for("react.lazy"), REACT_MEMO_TYPE = Symbol.for("react.memo"), REACT_CONTEXT_TYPE = Symbol.for("react.context"), REACT_FORWARD_REF_TYPE = Symbol.for("react.forward_ref"), REACT_STRICT_MODE_TYPE = Symbol.for("react.strict_mode"), REACT_PROFILER_TYPE = Symbol.for("react.profiler"), REACT_SUSPENSE_TYPE = Symbol.for("react.suspense"), REACT_SUSPENSE_LIST_TYPE = Symbol.for("react.suspense_list"), REACT_ACTIVITY_TYPE = Symbol.for("react.activity");
var objectIs = Object.is, hasOwnProperty = Object.prototype.hasOwnProperty, isArrayImpl = Array.isArray, isHydrating = !1, contextStackCursor = { current: null };
function isHostHoistableType() { return !1; }
function getIteratorFn() { return null; }
${bloc(react, 'function ReactElement(')}
${bloc(react, 'exports.createElement = ').replace('exports.createElement = function', 'function createElement')}
${['shallowEqual', 'FiberNode', 'createFiberImplClass', 'shouldConstruct', 'createWorkInProgress', 'createFiberFromTypeAndProps', 'createFiberFromFragment', 'createFiberFromText', 'coerceRef', 'throwOnInvalidObjectTypeImpl', 'createChildReconciler', 'bubbleProperties'].map(f).join('\n')}
var reconcile = createChildReconciler(!0), mount = createChildReconciler(!1);
${fs.readFileSync(path.join(__dirname, 'pilote.js'), 'utf8')}`;
fs.writeFileSync(path.join(__dirname, 'react-noyau.js'), out); console.log(out.length);
