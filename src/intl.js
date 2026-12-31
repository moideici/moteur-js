// Intl : lu seulement au premier usage. Données par langue dans intl.bin (voir outils/intl.js), une langue à la fois.
const TETE = JSON.parse(N.tard('intl/')), LOC = TETE.locales.split(' '), DONNEES = new Map(), LAISSE = Symbol();
const donnees = l => { let d = DONNEES.get(l); if (!d) { d = JSON.parse(N.tard('intl/' + l)); if (d.b) d = { ...Object.fromEntries(Object.entries(donnees(d.b)).filter(([k]) => k[0] !== '_')), ...d }; DONNEES.set(l, d); } return d; };
const lignes = (d, k) => { const c = '_' + k; return d[c] || (d[c] = d[k].split('\n')); };
const erreur = (T, m) => { throw new T(m); };
// `new.target.prototype` n'est pas un objet : le repli est celui du constructeur, dans le royaume de `new.target`.
const repli = (o, C, nt) => { if (nt !== C && Object.getPrototypeOf(o) === N.pendant(nt, Object.prototype)) Object.setPrototypeOf(o, N.pendant(nt, C.prototype)); };
const VOISINES = { 'zh-HK': 'zh-TW', 'zh-MO': 'zh-TW', 'zh-Hant': 'zh-TW', 'en-IE': 'en-GB', 'en-NZ': 'en-AU', 'en-ZA': 'en-GB', 'en-IN': 'en-GB', 'en-001': 'en-GB', 'es-419': 'es-MX', 'es-US': 'es-MX', 'pt-AO': 'pt-PT', 'pt-MZ': 'pt-PT', 'pt-CH': 'pt-PT', 'nb-NO': 'nb', 'fr-LU': 'fr', 'de-LI': 'de-CH' };
const ANCIENS = { no: 'nb', iw: 'he', in: 'id', ji: 'yi', tl: 'fil', mo: 'ro' };
// Alias de CLDR (UTS 35), relevés sur ICU.
const paires = (s) => new Map(s.split(' ').map((x) => x.split(':')));
const AL_LANGUE = paires('aam:aas aar:aa abk:ab adp:dz afr:af agp:apf ais:ami ajp:apc ajt:aeb aju:jrb aka:ak alb:sq als:sq amh:am ara:ar arb:ar arg:an arm:hy asd:snz asm:as aue:ktz ava:av ave:ae aym:ay ayr:ay ayx:nun aze:az azj:az bak:ba bam:bm baq:eu baz:nvo bcc:bal bcl:bik bel:be ben:bn bgm:bcg bhk:fbl bic:bir bih:bho bis:bi bjd:drl bjq:bzc bkb:ebk blg:iba bod:bo bos:bs bre:br btb:beb bul:bg bur:my bxk:luy bxr:bua cat:ca ccq:rki ces:cs cha:ch che:ce chi:zh chu:cu chv:cv cjr:mom cka:cmr cld:syr cls:sa cmk:xch cmn:zh cnr:sr-ME cor:kw cos:co coy:pij cqu:quh cre:cr cwd:cr cym:cy cze:cs daf:dnj dan:da dap:njz dek:sqm deu:de dgo:doi dhd:mwr dik:din diq:zza dit:dif div:dv djl:dze dkl:aqd drh:mn drr:kzk drw:fa-AF dud:uth duj:dwu dut:nl dwl:dbt dzo:dz ekk:et ell:el elp:amq emk:man eng:en epo:eo esk:ik est:et eus:eu ewe:ee fao:fo fas:fa fat:ak fij:fj fin:fi fra:fr fre:fr fry:fy fuc:ff ful:ff gav:dev gaz:om gbc:wny gbo:grb geo:ka ger:de gfx:vaj ggn:gvr ggo:esg ggr:gtu gio:aou gla:gd gle:ga glg:gl gli:kzk glv:gv gno:gon gom:kok gre:el grn:gn gti:nyc gug:gn guj:gu guv:duz gya:gba hat:ht hau:ha hbs:sr-Latn hdn:hai hea:hmn heb:he her:hz him:srx hin:hi hmo:ho hrr:jal hrv:hr hun:hu hye:hy ibi:opa ibo:ig ice:is ido:io iii:ii ike:iu iku:iu ile:ie ill:ilm ilw:gal in:id ina:ia ind:id ipk:ik isl:is ita:it iw:he izi:eza jar:jgk jav:jv jaw:jv jeg:oyb ji:yi jpn:ja jw:jv kal:kl kan:kn kas:ks kat:ka kau:kr kaz:kk kdv:zkd kgc:tdf kgd:ncq kgh:kml kgm:plu khk:mn khm:km kik:ki kin:rw kir:ky kmr:ku knc:kr kng:kg koj:kwv kom:kv kon:kg kor:ko kpp:jkm kpv:kv krm:bmf ktr:dtp kua:kj kur:ku kvs:gdj kwq:yam kxe:tvd kxl:kru kzh:dgl kzj:dtp kzt:dtp lak:ksp lao:lo lat:la lav:lv lbk:bnc leg:enl lii:raq lim:li lin:ln lit:lt llo:ngt lmm:rmx ltz:lb lub:lu lug:lg lvs:lv mac:mk mah:mh mal:ml mao:mi mar:mr may:ms meg:cir mgx:jbk mhr:chm mkd:mk mlg:mg mlt:mt mnt:wnn mo:ro mof:xnt mol:ro mon:mn mri:mi msa:ms mst:mry mup:raj mwd:dmw mwj:vaj mya:my myd:aog myt:mry nad:xny nau:na nav:nv nbf:nru nbl:nr nbx:gll ncp:kdz nde:nd ndo:ng nep:ne nld:nl nln:azd nlr:nrk nno:nn nns:nbr nnx:ngv nob:nb nom:cbr noo:dtd nor:no npi:ne nte:eko nts:pij nxu:bpp nya:ny oci:oc ojg:oj oji:oj ori:or orm:om ory:or oss:os oun:vaj pan:pa pat:kxr pbu:ps pcr:adx per:fa pes:fa pli:pi plt:mg pmc:huw pmk:crr pmu:phr pnb:lah pol:pl por:pt ppa:bfy ppr:lcq prp:gu prs:fa-AF pry:prt pus:ps puz:pub que:qu quz:qu rmr:emx rmy:rom roh:rm ron:ro rum:ro run:rn rus:ru sag:sg san:sa sap:aqt sca:hle scc:sr scr:hr sgl:isk sh:sr-Latn sin:si skk:oyb slk:sk slo:sk slv:sl smd:kmb sme:se smo:sm sna:sn snb:iba snd:sd som:so sot:st spa:es spy:kln sqi:sq src:sc srd:sc srp:sr ssw:ss sul:sgd sum:ulw sun:su swa:sw swc:sw-CD swe:sv swh:sw szd:umi tah:ty tam:ta tat:tt tdu:dtp tel:te tgg:bjp tgk:tg tgl:fil tha:th thc:tpo thw:ola thx:oyb tib:bo tid:itd tie:ras tir:ti tkk:twm tl:fil tlw:weo tmk:tdg tmp:tyj tne:kak tnf:fa-AF ton:to tpw:tpn tsf:taj tsn:tn tso:ts ttq:tmh tuk:tk tur:tr twi:ak uig:ug ukr:uk umu:del unp:wro uok:ema urd:ur uzb:uz uzn:uz ven:ve vie:vi vol:vo wel:cy wgw:wgb wit:nol wiw:nwo wln:wa wol:wo xba:cax xho:xh xia:acn xkh:waw xpe:kpe xrq:dmw xsj:suj xsl:den xss:zko ybd:rki ydd:yi yen:ynq yid:yi yiy:yrm yma:lrr ymt:mtm yor:yo yos:zom yuu:yug zai:zap zha:za zho:zh zir:scv zkb:kjh zsm:ms zul:zu zyb:za');
const AL_REGION = paires('AN:CW BU:MM CS:RS CT:KI DD:DE DY:BJ FQ:AQ FX:FR HV:BF JT:UM MI:UM NH:VU NQ:AQ NT:SA PC:FM PU:UM PZ:PA QU:EU RH:ZW SU:RU TP:TL UK:GB VD:VN WK:UM YD:YE YU:RS ZR:CD 004:AF 008:AL 010:AQ 012:DZ 016:AS 020:AD 024:AO 028:AG 031:AZ 032:AR 036:AU 040:AT 044:BS 048:BH 050:BD 051:AM 052:BB 056:BE 060:BM 062:034 064:BT 068:BO 070:BA 072:BW 074:BV 076:BR 084:BZ 086:IO 090:SB 092:VG 096:BN 100:BG 104:MM 108:BI 112:BY 116:KH 120:CM 124:CA 132:CV 136:KY 140:CF 144:LK 148:TD 152:CL 156:CN 158:TW 162:CX 166:CC 170:CO 172:RU 174:KM 175:YT 178:CG 180:CD 184:CK 188:CR 191:HR 192:CU 196:CY 200:CZ 203:CZ 204:BJ 208:DK 212:DM 214:DO 218:EC 222:SV 226:GQ 230:ET 231:ET 232:ER 233:EE 234:FO 238:FK 239:GS 242:FJ 246:FI 248:AX 249:FR 250:FR 254:GF 258:PF 260:TF 262:DJ 266:GA 268:GE 270:GM 275:PS 276:DE 278:DE 280:DE 288:GH 292:GI 296:KI 300:GR 304:GL 308:GD 312:GP 316:GU 320:GT 324:GN 328:GY 332:HT 334:HM 336:VA 340:HN 344:HK 348:HU 352:IS 356:IN 360:ID 364:IR 368:IQ 372:IE 376:IL 380:IT 384:CI 388:JM 392:JP 398:KZ 400:JO 404:KE 408:KP 410:KR 414:KW 417:KG 418:LA 422:LB 426:LS 428:LV 430:LR 434:LY 438:LI 440:LT 442:LU 446:MO 450:MG 454:MW 458:MY 462:MV 466:ML 470:MT 474:MQ 478:MR 480:MU 484:MX 492:MC 496:MN 498:MD 499:ME 500:MS 504:MA 508:MZ 512:OM 516:NA 520:NR 524:NP 528:NL 530:CW 531:CW 532:CW 533:AW 534:SX 535:BQ 536:SA 540:NC 548:VU 554:NZ 558:NI 562:NE 566:NG 570:NU 574:NF 578:NO 580:MP 581:UM 582:FM 583:FM 584:MH 585:PW 586:PK 591:PA 598:PG 600:PY 604:PE 608:PH 612:PN 616:PL 620:PT 624:GW 626:TL 630:PR 634:QA 638:RE 642:RO 643:RU 646:RW 652:BL 654:SH 659:KN 660:AI 662:LC 663:MF 666:PM 670:VC 674:SM 678:ST 682:SA 686:SN 688:RS 690:SC 694:SL 702:SG 703:SK 704:VN 705:SI 706:SO 710:ZA 716:ZW 720:YE 724:ES 728:SS 729:SD 732:EH 736:SD 740:SR 744:SJ 748:SZ 752:SE 756:CH 760:SY 762:TJ 764:TH 768:TG 772:TK 776:TO 780:TT 784:AE 788:TN 792:TR 795:TM 796:TC 798:TV 800:UG 804:UA 807:MK 810:RU 818:EG 826:GB 830:JE 831:GG 832:JE 833:IM 834:TZ 840:US 850:VI 854:BF 858:UY 860:UZ 862:VE 876:WF 882:WS 886:YE 887:YE 890:RS 891:RS 894:ZM 958:AA 959:QM 960:QN 962:QP 963:QQ 964:QR 965:QS 966:QT 967:EU 968:QV 969:QW 970:QX 971:QY 972:QZ 973:XA 974:XB 975:XC 976:XD 977:XE 978:XF 979:XG 980:XH 981:XI 982:XJ 983:XK 984:XL 985:XM 986:XN 987:XO 988:XP 989:XQ 990:XR 991:XS 992:XT 993:XU 994:XV 995:XW 996:XX 997:XY 998:XZ 999:ZZ');
const AL_SIGNES = paires('BR:bzs CO:csn DD:gsg DE:gsg DK:dsl ES:ssp FR:fsl FX:fsl GB:bfi GR:gss IE:isg IT:ise JP:jsl MX:mfs NI:ncs NL:dse NO:nsl PT:psr SE:swl UK:bfi US:ase ZA:sfs');
const AL_VALEUR = { ca: paires('islamicc:islamic-civil ethiopic-amete-alem:ethioaa'), ks: paires('primary:level1 tertiary:level3'), ms: paires('imperial:uksystem'), tz: paires('aqams:aqmcm cnckg:cnsha cnhrb:cnsha cnkhg:cnurc cuba:cuhav eire:iedub egypt:egcai est:papty gmt0:gmt hongkong:hkhkg iceland:isrey iran:irthr israel:jeruslm jamaica:jmkin japan:jptyo libya:lytip mst:usphx navajo:usden poland:plwaw portugal:ptlis prc:cnsha roc:twtpe rok:krsel turkey:trist uct:utc usnavajo:usden zulu:utc nz:tz camtr:cator mxstis:mxtij'), rg: paires('no23:no50 cn11:cnbj cn12:cntj cn13:cnhe cn14:cnsx cn15:cnmn cn21:cnln cn22:cnjl cn23:cnhl cn31:cnsh cn32:cnjs cn33:cnzj cn34:cnah cn35:cnfj cn36:cnjx cn37:cnsd cn41:cnha cn42:cnhb cn43:cnhn cn44:cngd cn45:cngx cn46:cnhi cn50:cncq cn51:cnsc cn52:cngz cn53:cnyn cn54:cnxz cn61:cnsn cn62:cngs cn63:cnqh cn64:cnnx cn65:cnxj cn71:twzzzz cn91:hkzzzz cn92:mozzzz fi01:axzzzz frg:frges frf:frcvl nlaw:awzzzz nlcw:cwzzzz nlsx:sxzzzz usas:aszzzz usgu:guzzzz usmp:mpzzzz uspr:przzzz usum:umzzzz usvi:vizzzz fra:frges cz10a:cz110 lud:lucl') };
AL_VALEUR.sd = AL_VALEUR.rg;
const AL_ENTIERES = paires('art-lojban:jbo cel-gaulish:xtg zh-guoyu:zh zh-hakka:hak zh-xiang:hsn hy-arevela:hy hy-arevmda:hyw');
const SOVIETIQUES = 'RU AM AZ BY EE GE KZ KG LV LT MD TJ TM UA UZ'.split(' ');
// Étiquettes de langue : lecture stricte, puis forme canonique.
const LANGUE = /^([a-z]{2,3}|[a-z]{5,8})$/, ECRITURE = /^[a-z]{4}$/, REGION = /^([a-z]{2}|\d{3})$/, VARIANTE = /^([a-z\d]{5,8}|\d[a-z\d]{3})$/, TYPE = /^[a-z\d]{3,8}(-[a-z\d]{3,8})*$/;
const faux = () => erreur(RangeError, 'Incorrect locale information provided');
// Langue, écriture, région et variantes en tête de `p` à partir de `i`.
const identite = (p, i) => {
  const t = { l: p[i++], s: '', r: '', v: [] };
  if (!LANGUE.test(t.l || '')) faux();
  if (ECRITURE.test(p[i] || '')) t.s = p[i++];
  if (REGION.test(p[i] || '')) t.r = p[i++];
  while (VARIANTE.test(p[i] || '')) { if (t.v.includes(p[i])) faux(); t.v.push(p[i++]); }
  return [t, i];
};
const majuscule = (s) => s && s[0].toUpperCase() + s.slice(1);
// Alias d'une identité : langue, région, variantes.
const aliaser = (t) => {
  const entier = t.v.find((v) => AL_ENTIERES.has(t.l + '-' + v));
  if (entier) { t.l = AL_ENTIERES.get(t.l + '-' + entier); t.v = t.v.filter((v) => v !== entier); }
  if (t.l === 'sgn' && AL_SIGNES.has(t.r.toUpperCase())) { t.l = AL_SIGNES.get(t.r.toUpperCase()); t.r = ''; }
  const a = AL_LANGUE.get(t.l);
  if (a) {
    const [l, x] = a.split('-');
    t.l = l;
    if (x && x.length === 4) t.s = t.s || x.toLowerCase();
    else if (x) t.r = t.r || x.toLowerCase();
  }
  if (t.v.includes('aaland')) { t.v = t.v.filter((v) => v !== 'aaland'); t.r = 'ax'; }
  if (t.v.includes('heploc')) t.v = t.v.filter((v) => v !== 'heploc' && v !== 'hepburn').concat('alalc97');
  t.v = t.v.map((v) => v === 'polytoni' ? 'polyton' : v).sort();
  if (t.r === 'su') {
    const m = maxi({ l: t.l, s: majuscule(t.s) || undefined, r: undefined, v: '' }).r;
    t.r = SOVIETIQUES.includes(m) ? m.toLowerCase() : 'ru';
  } else if (t.r && AL_REGION.has(t.r.toUpperCase())) t.r = AL_REGION.get(t.r.toUpperCase()).toLowerCase();
  return t;
};
const etiquette = (s) => {
  if (!/^[a-z\d]+(-[a-z\d]+)*$/i.test(s)) faux();
  const p = s.toLowerCase().split('-');
  let [t, i] = identite(p, 0);
  aliaser(t);
  const u = {}, attributs = [], ext = [];
  let x = '';
  const vus = [];
  while (i < p.length) {
    const un = p[i++];
    if (un.length !== 1 || vus.includes(un)) faux();
    vus.push(un);
    const debut = i;
    if (un === 'x') {
      while (i < p.length && p[i].length <= 8) i++;
      if (i === debut || i < p.length) faux();
      x = '-x-' + p.slice(debut).join('-');
    } else if (un === 'u') {
      while (/^[a-z\d]{3,8}$/.test(p[i] || '')) { if (!attributs.includes(p[i])) attributs.push(p[i]); i++; }
      while (/^[a-z\d][a-z]$/.test(p[i] || '')) {
        const cle = p[i++], d = i;
        while (/^[a-z\d]{3,8}$/.test(p[i] || '')) i++;
        if (!(cle in u)) u[cle] = motCle(cle, p.slice(d, i).join('-'));
      }
      if (i === debut) faux();
      attributs.sort();
    } else if (un === 't') {
      let langue = '';
      if (LANGUE.test(p[i] || '')) { const [l, j] = identite(p, i); aliaser(l); i = j; langue = [l.l, l.s, l.r, ...l.v].filter(Boolean).join('-'); }
      const champs = [];
      while (/^[a-z]\d$/.test(p[i] || '')) {
        const cle = p[i++], d = i;
        while (/^[a-z\d]{3,8}$/.test(p[i] || '')) i++;
        if (i === d) faux();
        const v = p.slice(d, i).join('-');
        champs.push(cle + '-' + (cle === 'm0' && v === 'names' ? 'prprname' : v));
      }
      if (i === debut) faux();
      champs.sort();
      ext.push(['t', langue, ...champs].filter(Boolean).join('-'));
    } else {
      while (/^[a-z\d]{2,8}$/.test(p[i] || '')) i++;
      if (i === debut) faux();
      ext.push([un, ...p.slice(debut, i)].join('-'));
    }
  }
  return { l: t.l, s: majuscule(t.s) || undefined, r: t.r ? t.r.toUpperCase() : undefined, v: t.v.map((v) => '-' + v).join(''), a: attributs, u, e: ext, x };
};
// Valeur canonique d'un mot-clé `-u-`.
const motCle = (cle, v) => {
  if (v === 'yes' && (cle === 'kb' || cle === 'kc' || cle === 'kh' || cle === 'kk' || cle === 'kn')) return '';
  const a = AL_VALEUR[cle];
  return a && a.get(v) || (v === 'true' ? '' : v);
};
const ecrire = (t, sansU) => {
  const u = sansU ? [] : [...(t.a || []), ...Object.keys(t.u).sort().map((k) => k + (t.u[k] && t.u[k] !== 'true' ? '-' + t.u[k] : ''))];
  const e = [...t.e.map((x) => '-' + x), ...(u.length ? ['-u-' + u.join('-')] : [])].sort();
  return t.l + (t.s ? '-' + t.s : '') + (t.r ? '-' + t.r : '') + t.v + e.join('') + t.x;
};
// Posé avec `Locale` : son étiquette, sans passer par `toString`.
let ETIQUETTE;
const canons = l => { if (l === undefined) return []; if (l === null) erreur(TypeError, 'Cannot convert undefined or null to object'); if (typeof l === 'string' || l instanceof Locale) l = [l]; const O = Object(l), n = Math.min(Math.max(Math.trunc(+O.length) || 0, 0), Number.MAX_SAFE_INTEGER), r = []; for (let k = 0; k < n; k++) { if (!(k in O)) continue; const x = O[k]; if (typeof x !== 'string' && !(x && typeof x === 'object')) erreur(TypeError, 'Incorrect locale information provided'); const s = ecrire(etiquette(typeof x === 'string' ? x : ETIQUETTE(x))); if (!r.includes(s)) r[r.length] = s; } return r; };
const trouver = t => { const r = t.r ? t.l + '-' + t.r : t.l; for (const k of [r, VOISINES[r], t.s && VOISINES[t.l + '-' + t.s], ANCIENS[t.l] || t.l]) if (k && LOC.includes(k)) return k; return null; };
const defaut = () => O.langue();
// Langue retenue : [étiquette rendue, données, extensions -u-].
const choisir = l => { for (const s of [...canons(l), defaut()]) { const t = etiquette(s), k = trouver(t); if (k) return [ecrire({ ...t, v: '', e: [], x: '' }, true), donnees(k), t.u]; } return ['en-US', donnees('en'), {}]; };
const opt = (o, k, l, d) => { let v = o[k]; if (v === undefined) return d; v = `${v}`; if (l && !l.includes(v)) erreur(RangeError, 'Value ' + v + ' out of range for Intl.' + opt.n + ' options property ' + k); return v; };
const ent = (o, k, a, b, d) => { let v = o[k]; if (v === undefined) return d; v = Number(v); if (!(v >= a && v <= b)) erreur(RangeError, k + ' value is out of range.'); return Math.floor(v); };
const objet = o => o === undefined ? Object.create(null) : o === null ? erreur(TypeError, 'Cannot convert undefined or null to object') : Object(o);
const joindre = p => { let s = ''; for (const x of p) s += x.value; return s; };
const gabarit = (s, d, c) => { if (!s.includes('~')) return s; const l = s.split('~'), i = d.c.indexOf(c); return l[i < 0 ? l.length - 1 : i]; };
const CATS = { z: 'zero', 1: 'one', 2: 'two', f: 'few', m: 'many', o: 'other' };
const deplier = s => s.replace(/(.)\{(\d+)\}/g, (_, c, n) => c.repeat(+n));
// Chiffres d'autres écritures.
const CHIFFRES = { arab: 0x660, arabext: 0x6F0, beng: 0x9E6, deva: 0x966, fullwide: 0xFF10, gujr: 0xAE6, guru: 0xA66, khmr: 0x17E0, knda: 0xCE6, laoo: 0xED0, limb: 0x1946, mlym: 0xD66, mong: 0x1810, mymr: 0x1040, orya: 0xB66, tamldec: 0xBE6, telu: 0xC66, thai: 0xE50, tibt: 0xF20 };
const enChiffres = (s, nu) => { const b = CHIFFRES[nu]; return b ? s.replace(/\d/g, c => String.fromCharCode(b + +c)) : nu === 'hanidec' ? s.replace(/\d/g, c => '〇一二三四五六七八九'[c]) : s; };
const avecNu = (loc, u, nu) => u.nu === nu && !/-u-/.test(loc) ? loc + '-u-nu-' + nu : loc;
const numerotation = (o, u, d) => { const v = opt(o, 'numberingSystem'); if (v !== undefined && !/^[a-z\d]{3,8}(-[a-z\d]{3,8})*$/i.test(v)) erreur(RangeError, 'Invalid numberingSystem : ' + v); for (const x of [v, u.nu]) if (x && (x === 'latn' || x === 'hanidec' || CHIFFRES[x])) return x; return d.nu || 'latn'; };

// — Nombres. Décimal : { n: négatif, c: chiffres, e: place de la virgule }, valeur 0,c × 10^e —
const decimal = x => {
  if (typeof x === 'string') { const t = x.trim(); if (!/^[+-]?(\d+\.?\d*|\.\d+)(e[+-]?\d+)?$/i.test(t)) x = Number(t); else x = t; } if (typeof x === 'number') { if (x !== x) return { nan: true }; if (x === Infinity || x === -Infinity) return { inf: true, n: x < 0 }; if (x === 0) return { n: Object.is(x, -0), c: '', e: 0 }; }
  const m = /^([+-]?)(\d*)\.?(\d*)(?:e([+-]?\d+))?$/i.exec(String(x)), t = m[2] + m[3]; let i = 0; while (t[i] === '0') i++; let c = t.slice(i).replace(/0+$/, ''); return { n: m[1] === '-', c, e: c ? m[2].length + +(m[4] || 0) - i : 0 };
};
// Garde `k` chiffres.
const arrondir = (d, k, mode) => {
  if (k >= d.c.length) return d; const g = k < 0 ? '' : d.c.slice(0, k), reste = k < 0 ? '0' + d.c : d.c.slice(k); let plus; const mi = reste[0] > '5' || reste[0] === '5' && /[1-9]/.test(reste.slice(1)) ? 1 : reste[0] === '5' ? 0 : -1, impair = g && +g[g.length - 1] % 2 === 1;
  switch (mode) { case 'ceil': plus = !d.n; break; case 'floor': plus = d.n; break; case 'expand': plus = true; break; case 'trunc': plus = false; break; case 'halfCeil': plus = mi > 0 || !mi && !d.n; break; case 'halfFloor': plus = mi > 0 || !mi && d.n; break; case 'halfTrunc': plus = mi > 0; break; case 'halfEven': plus = mi > 0 || !mi && impair; break; default: plus = mi >= 0; }
  let c = g, e = d.e; if (plus) { let i = c.length - 1, s = ''; while (i >= 0 && c[i] === '9') { i--; } if (i < 0) { c = '1'; e = (k < 0 ? d.e - k : d.e) + 1; } else c = c.slice(0, i) + (+c[i] + 1) + s; }
  c = c.replace(/0+$/, ''); return { n: d.n, c, e: c ? e : 0 };
};
const MODES = ['ceil', 'floor', 'expand', 'trunc', 'halfCeil', 'halfFloor', 'halfExpand', 'halfTrunc', 'halfEven'];
const reglerChiffres = (r, o, mnfd, mxfd, compact) => {
  r.mi = ent(o, 'minimumIntegerDigits', 1, 21, 1); const a = o.minimumFractionDigits, b = o.maximumFractionDigits, c = o.minimumSignificantDigits, d = o.maximumSignificantDigits; r.ri = ent(o, 'roundingIncrement', 1, 5000, 1); r.rm = opt(o, 'roundingMode', MODES, 'halfExpand'); r.rp = opt(o, 'roundingPriority', ['auto', 'morePrecision', 'lessPrecision'], 'auto'); r.tz = opt(o, 'trailingZeroDisplay', ['auto', 'stripIfInteger'], 'auto');
  const s = c !== undefined || d !== undefined, f = a !== undefined || b !== undefined; r.mode = 'f'; if (r.rp !== 'auto') r.mode = r.rp;
  if (s) { r.ms = ent(o, 'minimumSignificantDigits', 1, 21, 1); r.xs = ent(o, 'maximumSignificantDigits', r.ms, 21, 21); if (r.rp === 'auto') r.mode = 's'; }
  if (!s && !f && compact) { r.mode = 'c'; r.mf = r.xf = 0; r.ms = 1; r.xs = 2; return; }
  if (r.mode !== 's') { let x = ent(o, 'minimumFractionDigits', 0, 100, undefined), y = ent(o, 'maximumFractionDigits', 0, 100, undefined); if (x === undefined) x = y === undefined ? mnfd : Math.min(mnfd, y); if (y === undefined) y = Math.max(mxfd, x); if (x > y) erreur(RangeError, 'maximumFractionDigits value is out of range.'); r.mf = x; r.xf = y; if (r.mode !== 'f' && !s) { r.ms = 1; r.xs = 21; } }
};
// Applique les chiffres demandés : [décimal arrondi, zéros de fraction minimaux, chiffres significatifs minimaux].
const serrer = (r, d) => {
  const S = () => [arrondir(d, r.xs, r.rm), 0, r.ms], F = () => { if (r.ri > 1) { const v = Math.round((d.n ? -1 : 1) * Number('0.' + (d.c || '0') + 'e' + d.e) * 10 ** r.xf / r.ri) * r.ri; const x = decimal(v + 'e-' + r.xf); return [x, r.mf, 0]; } return [arrondir(d, d.e + r.xf, r.rm), r.mf, 0]; };
  if (r.mode === 's') return S(); if (r.mode === 'f') return F(); if (r.mode === 'c') return d.e >= 2 ? [arrondir(d, d.e, r.rm), 0, 0] : [arrondir(d, 2, r.rm), 0, 0]; const s = d.e - r.xs, f = -r.xf; return (r.mode === 'morePrecision' ? s <= f : s > f) ? S() : F();
};
const chiffresDe = (r, [d, mf, ms]) => { let i = d.e > 0 ? d.c.slice(0, d.e).padEnd(d.e, '0') : '0', f = d.e > 0 ? d.c.slice(d.e) : d.c ? '0'.repeat(-d.e) + d.c : ''; if (ms) { const n = d.c ? d.e > 0 ? i.length + f.length : d.c.length : 1; if (n < ms) f += '0'.repeat(ms - n); } f = f.padEnd(mf, '0'); if (r.tz === 'stripIfInteger' && /^0*$/.test(f)) f = ''; if (r.mi > i.length) i = i.padStart(r.mi, '0'); return [i, f]; };
const categorie = (d, i, f, serie = d._pc || (d._pc = deplier(d.pc))) => { if (f) return d.pd[6 + (i === '0' ? 0 : i === '1' ? 1 : i === '2' ? 2 : 3)]; const n = +i; if (n < 200) return serie[n]; return n % 1e6 === 0 ? d.pd[n === 1e6 ? 4 : 5] : serie[100 + +i.slice(-2)]; };
const symboles = d => d._s || (d._s = d.s.split('|'));
const corps = (F, i, f, groupe) => {
  const d = F.d, s = symboles(d), p = [], g = +d.g[0], pas = +d.g[1], v = (type, value) => p.push({ type, value: enChiffres(value, F.nu) });
  const seuil = groupe === 'always' ? 4 : groupe === 'min2' ? 5 : 3 + g; if (!groupe || i.length < seuil || !s[1]) v('integer', i); else { const l = [i.slice(-3)]; for (let k = i.length - 3; k > 0; k -= pas) l.unshift(i.slice(Math.max(0, k - pas), k)); l.forEach((x, k) => { if (k) p.push({ type: 'group', value: s[1] }); v('integer', x); }); }
  if (f) { p.push({ type: 'decimal', value: s[0] }); v('fraction', f); } return p;
};
const DEC = new Map(TETE.decimales.split(' ').map(x => [x.slice(0, 3), +x.slice(3)]));
const monnaie = (d, c) => { const m = d._m || (d._m = new Map(lignes(d, 'm').map(l => { const p = l.split('|'); return [p[0], p]; }))); return m.get(c) || [c, c, c, c, c]; };
const autour = (t, dedans, type, texte) => { const p = [], poser = s => { if (!s) return; const m = /^(\s*)([^]*?)(\s*)$/.exec(s); if (m[1]) p.push({ type: 'literal', value: m[1] }); if (m[2]) p.push({ type, value: m[2] }); if (m[3]) p.push({ type: 'literal', value: m[3] }); }, i = t.indexOf('0'); if (i < 0) { poser(t); return p; } poser(t.slice(0, i)); p.push(...dedans); poser(t.slice(i + 1)); return p; };
const partsNombre = (F, x) => {
  const { d, r } = F, s = symboles(d); let D = decimal(typeof x === 'bigint' ? String(x) : x), p, cat = 'o', zero = false; if (r.style === 'percent' && D.c) D = { ...D, e: D.e + 2 };
  if (D.nan) p = [{ type: 'nan', value: s[5] }]; else if (D.inf) p = [{ type: 'infinity', value: s[6] }];
  else if (r.notation === 'compact') {
    const l = lignes(d, 'k')[r.compactDisplay === 'long' ? 1 : 0].split('|'); let a = serrer(r, D), t = null, exact = ''; for (let k = 0; k < 2; k++) { const e = D.c ? D.e : 0; t = null; if (e >= 4) { const m = Math.min(e - 4, 11), n = +/^\d/.exec(l[m])[0] + (e - 15 > 0 ? e - 15 : 0), z = { ...D, e: n }; a = serrer(r, z); t = l[m].slice(1); [t, exact] = t.split('^'); if (a[0].e > n && k === 0) { D = { ...D, c: '1', e: e + 1 }; continue; } if (t.trim() === '0') { t = null; a = serrer(r, D); } } break; }
    const [i, f] = chiffresDe(r, a); zero = !a[0].c; cat = categorie(d, i, f); p = corps(F, i, f, r.useGrouping); if (exact && i === '1' && !f) p = [{ type: 'compact', value: exact }]; else if (t) p = autour(gabarit(t, d, cat), p, 'compact');
  } else if (r.notation === 'scientific' || r.notation === 'engineering') {
    const un = z => { const k = z.c ? z.e - 1 : 0, q = r.notation === 'engineering' ? Math.floor(k / 3) * 3 : k; return [q, serrer(r, { ...z, e: z.c ? z.e - q : 0 })]; }; let [q, a] = un(D); const lim = r.notation === 'engineering' ? 3 : 1; if (a[0].c && a[0].e > lim) [q, a] = un({ ...D, c: '1', e: D.e + 1 }); const [i, f] = chiffresDe(r, a); zero = !a[0].c; cat = categorie(d, i, f); p = [...corps(F, i, f, false), { type: 'exponentSeparator', value: s[7] }, ...(q < 0 ? [{ type: 'exponentMinusSign', value: s[2] }] : []), { type: 'exponentInteger', value: enChiffres(String(Math.abs(q)), F.nu) }];
  } else { const a = serrer(r, D), [i, f] = chiffresDe(r, a); zero = !a[0].c; cat = categorie(d, i, f); p = corps(F, i, f, r.useGrouping); }
  const neg = !!D.n; let signe = ''; switch (r.signDisplay) { case 'always': signe = neg ? '-' : '+'; break; case 'never': break; case 'exceptZero': signe = zero || D.nan ? '' : neg ? '-' : '+'; break; case 'negative': signe = neg && !zero ? '-' : ''; break; default: signe = neg ? '-' : ''; }
  let t = signe ? d.np : '0', sym = '', type = 'unit';
  if (r.style === 'percent') { t = d.pp.split('|')[signe ? 1 : 0]; sym = s[4]; type = 'percentSign'; } else if (r.style === 'currency') {
    const m = monnaie(d, r.currency), c = d.cp.split('|'); type = 'currency'; if (r.currencyDisplay === 'name') { sym = gabarit(m[4], d, cat); t = c[4].replace('0', () => signe ? d.np : '0'); } else { sym = r.currencyDisplay === 'code' ? r.currency : r.currencyDisplay === 'narrowSymbol' ? m[2] : m[1]; t = signe ? r.currencySign === 'accounting' && signe === '-' ? c[2] : c[1] : c[0]; if (/\p{L}$/u.test(sym)) t = t.replace('¤0', '¤\xa00').replace('¤-0', '¤\xa0-0'); if (/^\p{L}/u.test(sym)) t = t.replace('0¤', '0\xa0¤'); }
  } else if (r.style === 'unit') { const u = d._u || (d._u = new Map(lignes(d, 'u').map(l => { const q = l.split('|'); return [q[0], q]; }))), k = r.unitDisplay === 'long' ? 2 : r.unitDisplay === 'narrow' ? 3 : 1; let q = u.get(r.unit); if (q) q = gabarit(q[k], d, cat); else { const [a, b] = r.unit.split('-per-'); q = gabarit(u.get(a)[k], d, cat) + (k === 2 ? ' per ' : '/') + gabarit(u.get(b)[k], d, '1').replace('0', '').trim(); } if (signe) p.unshift({ type: signe === '-' ? 'minusSign' : 'plusSign', value: s[signe === '-' ? 2 : 3] }); return autour(q, p, 'unit'); }
  const R = []; let lit = ''; const vider = () => { if (lit) R.push({ type: 'literal', value: lit }); lit = ''; }; for (const c of t) if (c === '0') { vider(); R.push(...p); } else if (c === '-') { vider(); R.push(signe === '+' ? { type: 'plusSign', value: s[3] } : { type: 'minusSign', value: s[2] }); } else if (c === '¤') { vider(); R.push({ type, value: sym }); } else lit += c; vider(); return R;
};
const etat = new WeakMap(), de = (o, C) => { const e = etat.get(o); if (!e || e.C !== C) erreur(TypeError, 'Method Intl.' + C.name + '.prototype method called on incompatible receiver ' + (typeof o === 'object' ? Object.prototype.toString.call(o) : String(o))); return e; };
const UNITES_OK = 'acre bit byte celsius centimeter day degree fahrenheit fluid-ounce foot gallon gigabit gigabyte gram hectare hour inch kilobit kilobyte kilogram kilometer liter megabit megabyte meter microsecond mile mile-scandinavian milliliter millimeter millisecond minute month nanosecond ounce percent petabyte pound second stone terabit terabyte week yard year'.split(' ');
const preparerNombre = (l, o) => {
  opt.n = 'NumberFormat'; o = objet(o); const [loc, d, u] = choisir(l), r = {}; opt(o, 'localeMatcher', ['lookup', 'best fit']); const nu = numerotation(o, u, d); r.style = opt(o, 'style', ['decimal', 'percent', 'currency', 'unit'], 'decimal');
  let c = opt(o, 'currency'); if (c !== undefined && !/^[a-z]{3}$/i.test(c)) erreur(RangeError, 'Invalid currency code : ' + c); if (r.style === 'currency' && c === undefined) erreur(TypeError, 'Currency code is required with currency style.'); const cd = opt(o, 'currencyDisplay', ['code', 'symbol', 'narrowSymbol', 'name'], 'symbol'), cs = opt(o, 'currencySign', ['standard', 'accounting'], 'standard'); if (r.style === 'currency') { r.currency = c.toUpperCase(); r.currencyDisplay = cd; r.currencySign = cs; }
  const un = opt(o, 'unit'); if (un !== undefined && !un.split('-per-').every(x => UNITES_OK.includes(x))) erreur(RangeError, 'Invalid unit argument for Intl.NumberFormat() \'' + un + "'"); const ud = opt(o, 'unitDisplay', ['short', 'narrow', 'long'], 'short'); if (r.style === 'unit') { if (un === undefined) erreur(TypeError, 'Required option "unit" must not be undefined'); r.unit = un; r.unitDisplay = ud; }
  r.notation = opt(o, 'notation', ['standard', 'scientific', 'engineering', 'compact'], 'standard'); const m = r.style === 'currency' && r.notation === 'standard' ? DEC.has(r.currency) ? DEC.get(r.currency) : 2 : 0; reglerChiffres(r, o, m, r.style === 'currency' && r.notation === 'standard' ? m : r.style === 'percent' ? 0 : 3, r.notation === 'compact'); const k = opt(o, 'compactDisplay', ['short', 'long'], 'short'); if (r.notation === 'compact') r.compactDisplay = k;
  let g = o.useGrouping; const gd = r.notation === 'compact' ? 'min2' : 'auto'; if (g === undefined) g = gd; else if (g === true) g = 'always'; else if (!g) g = false; else { g = String(g); if (g === 'true' || g === 'false') g = gd; else if (!['min2', 'auto', 'always'].includes(g)) erreur(RangeError, 'Value ' + g + ' out of range for Intl.NumberFormat options property useGrouping'); } r.useGrouping = g; r.signDisplay = opt(o, 'signDisplay', ['auto', 'never', 'always', 'exceptZero', 'negative'], 'auto'); return { loc: avecNu(loc, u, nu), d, r, nu };
};
const chiffresRendus = (R, r) => { R.minimumIntegerDigits = r.mi; if (r.mode !== 's') { R.minimumFractionDigits = r.mf; R.maximumFractionDigits = r.xf; } if (r.mode !== 'f') { R.minimumSignificantDigits = r.ms; R.maximumSignificantDigits = r.xs; } };
const finRendus = (R, r) => { R.roundingIncrement = r.ri; R.roundingMode = r.rm; R.roundingPriority = r.mode === 'c' ? 'morePrecision' : r.rp; R.trailingZeroDisplay = r.tz; return R; };
function NumberFormat(l, o) { if (!new.target) return new NumberFormat(l, o); repli(this, NumberFormat, new.target); const e = preparerNombre(l, o); e.C = NumberFormat; etat.set(this, e); }
const intervalle = (a, b, sep) => { const A = joindre(a), B = joindre(b); if (A === B) return [{ type: 'approximatelySign', value: '~', source: 'shared' }, ...a.map(x => ({ ...x, source: 'shared' }))]; return [...a.map(x => ({ ...x, source: 'startRange' })), { type: 'literal', value: sep, source: 'shared' }, ...b.map(x => ({ ...x, source: 'endRange' }))]; };
const nombreDe = x => { if (typeof x === 'number' || typeof x === 'bigint' || typeof x === 'string') return x; if (x && typeof x === 'object') { x = x[Symbol.toPrimitive] ? x[Symbol.toPrimitive]('number') : x.valueOf(); if (typeof x === 'object') x = String(x); } return typeof x === 'string' || typeof x === 'bigint' ? x : Number(x); };
const methodes = (C, m) => { for (const k of Reflect.ownKeys(m)) { const d = Object.getOwnPropertyDescriptor(m, k); d.enumerable = false; Object.defineProperty(C.prototype, k, d); } Object.defineProperty(C.prototype, Symbol.toStringTag, { value: 'Intl.' + C.name, configurable: true }); Object.defineProperty(C, 'supportedLocalesOf', { value: { supportedLocalesOf(l) { const demandees = canons(l), o = arguments[1]; if (o !== undefined) { if (o === null) erreur(TypeError, 'Cannot convert undefined or null to object'); opt.n = C.name; opt(Object(o), 'localeMatcher', ['lookup', 'best fit']); } return demandees.filter(s => trouver(etiquette(s))); } }.supportedLocalesOf, writable: true, configurable: true }); Object.defineProperty(C, 'length', { value: C.name === 'DisplayNames' ? 2 : 0, configurable: true }); Object.defineProperty(C, 'prototype', { writable: false }); };
const lie = (e, f) => e.lie || (e.lie = f);
methodes(NumberFormat, {
  get format() { const e = de(this, NumberFormat); return lie(e, x => joindre(partsNombre(e, nombreDe(x)))); }, formatToParts(x) { return partsNombre(de(this, NumberFormat), nombreDe(x)); },
  formatRange(a, b) { return joindre(this.formatRangeToParts(a, b)); }, formatRangeToParts(a, b) { const e = de(this, NumberFormat); if (a === undefined || b === undefined) erreur(TypeError, 'start or end is undefined'); a = nombreDe(a); b = nombreDe(b); if (Number.isNaN(Number(a)) || Number.isNaN(Number(b))) erreur(RangeError, 'Invalid argument'); const x = partsNombre(e, a), y = partsNombre(e, b); return intervalle(x, y, e.r.style === 'currency' || e.r.style === 'unit' ? ' – ' : e.d.l.startsWith('ja') || e.d.l.startsWith('ko') ? '~' : '–'); },
  resolvedOptions() { const { loc, r, nu } = de(this, NumberFormat), R = { locale: loc, numberingSystem: nu, style: r.style }; for (const k of ['currency', 'currencyDisplay', 'currencySign', 'unit', 'unitDisplay']) if (r[k] !== undefined) R[k] = r[k]; chiffresRendus(R, r); R.useGrouping = r.useGrouping; R.notation = r.notation; if (r.compactDisplay) R.compactDisplay = r.compactDisplay; R.signDisplay = r.signDisplay; return finRendus(R, r); },
});
function PluralRules(l, o) { if (!new.target) erreur(TypeError, "Constructor Intl.PluralRules requires 'new'"); repli(this, PluralRules, new.target); opt.n = 'PluralRules'; o = objet(o); const [loc, d] = choisir(l), r = { type: opt(o, 'type', ['cardinal', 'ordinal'], 'cardinal') }; reglerChiffres(r, o, 0, 3); etat.set(this, { C: PluralRules, loc, d, r }); }
const pluriel = ({ d, r }, x) => { const D = decimal(Number(x)); if (D.nan || D.inf) return 'o'; const [i, f] = chiffresDe(r, serrer(r, D)); if (r.type === 'ordinal') { if (f) return 'o'; const s = d._po || (d._po = deplier(d.po)), n = +i; return n < 200 ? s[n] : s[100 + +i.slice(-2)]; } return categorie(d, i, f); };
methodes(PluralRules, { select(x) { return CATS[pluriel(de(this, PluralRules), x)]; }, selectRange(a, b) { if (a === undefined || b === undefined) erreur(TypeError, 'start and end cannot be undefined'); if (Number.isNaN(+a) || Number.isNaN(+b)) erreur(RangeError, 'Invalid argument'); return CATS[pluriel(de(this, PluralRules), b)]; }, resolvedOptions() { const { loc, d, r } = de(this, PluralRules), R = { locale: loc, type: r.type, notation: 'standard' }; chiffresRendus(R, r); const s = new Set(r.type === 'ordinal' ? deplier(d.po) : d.c); R.pluralCategories = ['few', 'many', 'one', 'two', 'zero', 'other'].filter(c => [...s].some(x => CATS[x] === c)); return finRendus(R, r); } });

// — Dates —
const ZONE_ANCIENNES = { 'Asia/Calcutta': 'Asia/Calcutta', 'US/Eastern': 'America/New_York', 'US/Pacific': 'America/Los_Angeles', 'US/Central': 'America/Chicago', 'Etc/UTC': 'UTC', GMT: 'UTC', 'Etc/GMT': 'UTC', 'Etc/UCT': 'UTC', UCT: 'UTC', Zulu: 'UTC' };
let fuseaux = null; const zoneDe = z => { const m = /^([+-])(\d\d)(?::?(\d\d))?$/.exec(z); if (m && +m[2] < 24 && +(m[3] || 0) < 60) return m[1] + m[2] + ':' + (m[3] || '00'); if (!fuseaux) { fuseaux = new Map(TETE.fuseaux.split(' ').map(x => [x.toLowerCase(), x])); for (const k in ZONE_ANCIENNES) fuseaux.set(k.toLowerCase(), ZONE_ANCIENNES[k]); fuseaux.set('asia/kolkata', 'Asia/Calcutta'); fuseaux.set('utc', 'UTC'); } const k = fuseaux.get(z.toLowerCase()); if (k) return k; if (N.fus(z, 0) === N.fus(z, 0)) return z; erreur(RangeError, 'Invalid time zone specified: ' + z); };
let zoneIci = null; const ici = () => zoneIci || (zoneIci = zoneDe(N.fusici()));
// Décalage : [secondes, été].
const decalage = (z, t) => { const m = /^([+-])(\d\d):(\d\d)$/.exec(z); if (m) return [(m[1] === '-' ? -1 : 1) * (m[2] * 3600 + m[3] * 60), false]; const v = N.fus(z, Math.floor(t / 1000)); if (v !== v) return [0, false]; const o = Math.floor(v); return [o, v !== o]; };
const nomZone = (e, z, t, s) => {
  const d = e.d, [o, ete] = decalage(z, t), dec = long => { const f = d.zo.split('|'), a = Math.abs(o), h = Math.floor(a / 3600), m = Math.floor(a % 3600 / 60); if (!a && !long) return f[2]; const g = long ? f[1] : f[0], n = long ? '05:45' : '5:45', x = (long ? String(h).padStart(2, '0') : String(h)) + (m || long ? ':' + String(m).padStart(2, '0') : ''); return (o < 0 ? g.replace('+', d.l.startsWith('fr') || symboles(d)[2] === '−' ? '−' : '-') : g).replace(n, x); };
  if (s === 'shortOffset' || s === 'longOffset') return dec(s === 'longOffset'); const n = meta(z); if (!n) return dec(s.startsWith('long')); const l = lignes(d, 'zn')[TETE.zones.split(' ').indexOf(n)].split('|'); return s === 'short' ? l[ete ? 1 : 0] : s === 'long' ? l[ete ? 3 : 2] : s === 'longGeneric' ? l[4] : l[5];
};
const META = { 'Europe/Paris': 'Brussels Berlin Madrid Rome Amsterdam Vienna Zurich Stockholm Oslo Copenhagen Prague Warsaw Budapest Belgrade Zagreb Ljubljana Bratislava Luxembourg Monaco Andorra Malta San_Marino Vatican Vaduz Tirane Skopje Sarajevo Podgorica Gibraltar', 'Europe/London': '', 'America/New_York': 'Toronto Detroit Montreal Nassau Port-au-Prince', 'America/Chicago': 'Winnipeg Menominee Matamoros', 'America/Denver': 'Boise Edmonton', 'America/Los_Angeles': 'Vancouver Tijuana', 'Asia/Tokyo': '', 'Asia/Shanghai': 'Macau', 'Asia/Kolkata': 'Calcutta', 'Europe/Athens': 'Helsinki Kiev Kyiv Bucharest Sofia Riga Tallinn Vilnius Chisinau Mariehamn', 'Europe/Moscow': 'Simferopol', 'Australia/Sydney': 'Melbourne Hobart', UTC: '' };
const meta = z => { if (META[z] !== undefined) return z; for (const k in META) { const [c] = k.split('/'); if (z.startsWith(c + '/') && META[k].split(' ').includes(z.slice(c.length + 1))) return k; } return null; };
const LW = ['', 'short', 'long', 'narrow'], LY = ['', 'numeric', '2-digit'], LM = ['', 'numeric', '2-digit', 'short', 'long', 'narrow'];
const TS = ['full', 'long', 'medium', 'short'], TZN = ['short', 'long', 'shortOffset', 'longOffset', 'shortGeneric', 'longGeneric'];
const JOURS = ['weekday', 'year', 'month', 'day'], HEURES = ['dayPeriod', 'hour', 'minute', 'second', 'fractionalSecondDigits'];
// Objets `Temporal` : chacun n'admet que ses champs, et se lit sans fuseau (sauf l'instant).
const JOUR_T = ['weekday', 'era', 'year', 'month', 'day'], HEURE_T = ['dayPeriod', 'hour', 'minute', 'second', 'fractionalSecondDigits'], CHAMPS_DT = [...JOUR_T, ...HEURE_T, 'timeZoneName'];
const TEMPORELS = { PlainDate: [JOUR_T, ['year', 'month', 'day']], PlainYearMonth: [['era', 'year', 'month'], ['year', 'month']], PlainMonthDay: [['month', 'day'], ['month', 'day']], PlainTime: [HEURE_T, ['hour', 'minute', 'second']], PlainDateTime: [[...JOUR_T, ...HEURE_T], ['year', 'month', 'day', 'hour', 'minute', 'second']], Instant: [CHAMPS_DT, ['year', 'month', 'day', 'hour', 'minute', 'second']] };
const genre = x => { if (typeof x !== 'object' || x === null) return ''; const t = Object.prototype.toString.call(x); return t.startsWith('[object Temporal.') ? t.slice(17, -1) : ''; };
const pourGenre = (e, k) => {
  const c = e.parGenre || (e.parGenre = {}); if (c[k]) return c[k];
  const [admis, defaut_] = TEMPORELS[k], r = {}, { dateStyle: ds, timeStyle: ts } = e.r, jour = k !== 'PlainTime', heure = k === 'PlainTime' || k === 'PlainDateTime' || k === 'Instant';
  if (ds || ts) {
    if (!(ds && jour) && !(ts && heure)) erreur(TypeError, 'Invalid option : ' + (ds ? 'dateStyle' : 'timeStyle'));
    if (ds && (k === 'PlainYearMonth' || k === 'PlainMonthDay')) { r.month = ds === 'full' || ds === 'long' ? 'long' : ds === 'medium' ? 'short' : 'numeric'; if (k === 'PlainMonthDay') r.day = 'numeric'; else r.year = ds === 'short' ? '2-digit' : 'numeric'; }
    else { if (jour) r.dateStyle = ds; if (heure) r.timeStyle = ts; }
  } else {
    const pris = e.donnes.filter(x => admis.includes(x));
    const compte = x => x !== 'era' && x !== 'timeZoneName';
    if (e.donnes.some(compte) && !pris.some(compte)) erreur(TypeError, 'No field of this object is selected by the options');
    for (const x of pris) r[x] = e.r[x];
    if (!pris.some(x => x !== 'era' && x !== 'timeZoneName')) for (const x of defaut_) r[x] = 'numeric';
  }
  if (r.hour || r.timeStyle) r.hourCycle = e.hc0;
  const f = { ...e, r, z: k === 'Instant' ? e.z : 'UTC', parGenre: undefined }; f.p = patronDate(f); return c[k] = f;
};
// [format à employer, millisecondes].
const valeur = (e, x) => {
  const k = genre(x); if (!k) return [e, instant(x)];
  if (!TEMPORELS[k]) erreur(TypeError, 'Temporal.' + k + ' is not supported by Intl.DateTimeFormat');
  if (k === 'Instant') return [pourGenre(e, k), x.epochMilliseconds];
  if (k !== 'PlainTime') { const c = x.calendarId, ici_ = e.cal || e.d.ca || 'gregory'; if (c !== ici_ && (c !== 'iso8601' || k === 'PlainYearMonth' || k === 'PlainMonthDay')) erreur(RangeError, 'Calendar mismatch: ' + c); }
  const texte = k === 'PlainTime' ? '1970-01-01T' + x.toString() : x.toString({ calendarName: 'always' }), m = /^([+-]?\d+)-(\d\d)-(\d\d)(?:T(\d\d):(\d\d)(?::(\d\d)(\.\d+)?)?)?/.exec(texte), t = new Date(0);
  t.setUTCFullYear(+m[1], m[2] - 1, +m[3]); t.setUTCHours(+(m[4] || 12), +(m[5] || 0), +(m[6] || 0), m[7] ? Math.trunc(m[7] * 1000) : 0);
  return [pourGenre(e, k), t.getTime()];
};
const preparerDate = (l, o, exige, dft) => {
  opt.n = 'DateTimeFormat'; o = objet(o); const [loc, d, u] = choisir(l), r = {}, h12 = o.hour12 === undefined ? undefined : !!o.hour12, hc = opt(o, 'hourCycle', ['h11', 'h12', 'h23', 'h24']); opt(o, 'localeMatcher', ['lookup', 'best fit']); const ca = opt(o, 'calendar'); if (ca !== undefined && !/^[a-z\d]{3,8}(-[a-z\d]{3,8})*$/i.test(ca)) erreur(RangeError, 'Invalid calendar : ' + ca); const nu = numerotation(o, u, d);
  const z = o.timeZone === undefined ? ici() : zoneDe(String(o.timeZone)); r.weekday = opt(o, 'weekday', ['narrow', 'short', 'long']); r.era = opt(o, 'era', ['narrow', 'short', 'long']); r.year = opt(o, 'year', LY); r.month = opt(o, 'month', LM); r.day = opt(o, 'day', LY); r.dayPeriod = opt(o, 'dayPeriod', ['narrow', 'short', 'long']); r.hour = opt(o, 'hour', LY); r.minute = opt(o, 'minute', LY); r.second = opt(o, 'second', LY); r.fractionalSecondDigits = ent(o, 'fractionalSecondDigits', 1, 3); r.timeZoneName = opt(o, 'timeZoneName', TZN); opt(o, 'formatMatcher', ['basic', 'best fit']); r.dateStyle = opt(o, 'dateStyle', TS); r.timeStyle = opt(o, 'timeStyle', TS);
  const donnes = CHAMPS_DT.filter(k => r[k] !== undefined), b0 = d.hc, hc0 = h12 !== undefined ? h12 ? b0 === 'h11' ? 'h11' : 'h12' : 'h23' : hc || (['h11', 'h12', 'h23', 'h24'].includes(u.hc) ? u.hc : b0);
  if (r.dateStyle || r.timeStyle) { for (const k of [...JOURS, 'era', ...HEURES, 'timeZoneName']) if (r[k] !== undefined) erreur(TypeError, "Can't set option " + k + ' when ' + (r.dateStyle ? 'dateStyle' : 'timeStyle') + ' is used'); if (exige === 'date' && r.timeStyle) erreur(TypeError, 'Invalid option : timeStyle'); if (exige === 'time' && r.dateStyle) erreur(TypeError, 'Invalid option : dateStyle'); }
  else { let manque = true; if (exige !== 'time' && JOURS.some(k => r[k] !== undefined)) manque = false; if (exige !== 'date' && HEURES.some(k => r[k] !== undefined)) manque = false; if (manque && dft !== 'time') r.year = r.month = r.day = 'numeric'; if (manque && dft !== 'date') r.hour = r.minute = r.second = 'numeric'; }
  if (r.hour || r.timeStyle) { const b = d.hc; r.hourCycle = h12 !== undefined ? h12 ? b === 'h11' ? 'h11' : 'h12' : 'h23' : hc || (['h11', 'h12', 'h23', 'h24'].includes(u.hc) ? u.hc : b); } const e = { loc: avecNu(loc, u, nu), d, r, z, nu, donnes, hc0, cal: ca || u.ca }; e.p = patronDate(e); return e;
};
const patronDate = ({ d, r }) => {
  const h12 = r.hourCycle === 'h12' || r.hourCycle === 'h11', T = d._t || (d._t = [...d.t].map(c => { const n = c === '\u0200' ? 92 : c.charCodeAt(0); return n < 0x100 ? n - 40 : n === 92 ? 52 : n - 0x100; })); let D = '', H = '', j = 3;
  if (r.dateStyle || r.timeStyle) { if (r.dateStyle) D = lignes(d, 'ds')[TS.indexOf(r.dateStyle)]; if (r.timeStyle) H = lignes(d, 'ts')[(h12 ? 0 : 4) + TS.indexOf(r.timeStyle)]; if (!D || !H) return D || H; j = 4 + TS.indexOf(r.dateStyle); return lignes(d, 'j')[j].replace(/[01]/g, c => c === '0' ? D : H); }
  if (r.weekday || r.year || r.month || r.day) { D = lignes(d, 'd')[T[((LW.indexOf(r.weekday || '') * 3 + LY.indexOf(r.year || '')) * 6 + LM.indexOf(r.month || '')) * 3 + LY.indexOf(r.day || '')]]; if (r.era) D = r.year && !r.month && !r.day ? d.ey : r.year === 'numeric' && r.month === 'numeric' && r.day ? d.ed : D.replace(/%[yY]/, x => x + ' %e'); j = r.month === 'long' ? r.weekday ? 0 : 1 : r.month === 'short' ? 2 : 3; if (r.month === 'short' && r.weekday) j = 2; } else if (r.era) D = '%e';
  if (r.hour) { H = lignes(d, 'h')[(h12 ? 0 : 6) + (r.hour === '2-digit' ? 3 : 0) + (r.second ? 2 : r.minute ? 1 : 0)]; } else if (r.minute && r.second) H = lignes(d, 'h')[12]; else if (r.minute) H = r.minute === '2-digit' ? '%i' : '%i'; else if (r.second) H = '%k';
  if (r.fractionalSecondDigits) H = /%[ck]/.test(H) ? H.replace(/%[ck]/, x => x + symboles(d)[0] + '%f') : H + '%f'; if (r.dayPeriod && !/%p/.test(H) && h12) H += ' %p';
  if (r.timeZoneName) { const z = lignes(d, 'z'); if (r.hour) { const avant = H; H = lignes(d, d.ho && r.minute !== '2-digit' && /Offset$/.test(r.timeZoneName) ? 'ho' : 'hz')[(h12 ? 0 : 3) + (r.second ? 2 : r.minute ? 1 : 0)]; if (r.hour === '2-digit') H = H.replace('%h', '%H'); if (r.fractionalSecondDigits) H = H.replace(/%[ck]/, x => x + symboles(d)[0] + '%f'); if (!H) H = avant; } else if (H) H += ' %z'; else D = D ? z[1].replace('0', () => D) : '%z'; }
  return D && H ? lignes(d, 'j')[j].replace(/[01]/g, c => c === '0' ? D : H) : D || H;
};
const calendrier = (ca, x) => {
  let y = x.getUTCFullYear(), mo = x.getUTCMonth(), j = x.getUTCDate(); if (ca === 'buddhist') y += 543; else if (ca === 'persian') {
    // Cycle de 33 ans, dont 8 bissextiles.
    const n = Math.floor(x.getTime() / 864e5) + 492268, dep = a => 365 * (a - 1) + Math.floor((8 * a + 21) / 33); let a = Math.floor(n / 365.2422) + 2; while (dep(a) > n) a--; const k = n - dep(a); y = a; mo = k < 186 ? Math.floor(k / 31) : 6 + Math.floor((k - 186) / 30); j = k < 186 ? k % 31 + 1 : (k - 186) % 30 + 1; }
  return { y, mo, j };
};
const champs = (e, t) => { const [o] = decalage(e.z, t), x = new Date(t + o * 1000); return { t, ...calendrier(e.d.ca, x), w: x.getUTCDay(), h: x.getUTCHours(), m: x.getUTCMinutes(), s: x.getUTCSeconds(), f: x.getUTCMilliseconds() }; };
const deux = n => n < 10 ? '0' + n : String(n), noms = (d, k) => { const c = '_n' + k; return d[c] || (d[c] = (d.n[k] || d.n[k.toLowerCase()] || (k === 'X' ? d.n.W : k === 'x' ? d.n.w : '')).split('|')); };
const TYPES_D = { y: 'year', Y: 'year', d: 'day', D: 'day', h: 'hour', H: 'hour', m: 'minute', i: 'minute', c: 'second', k: 'second', p: 'dayPeriod', z: 'timeZoneName', e: 'era', f: 'fractionalSecond', n: 'month', N: 'month', l: 'month', L: 'month', s: 'month', S: 'month', a: 'month', W: 'weekday', X: 'weekday', w: 'weekday', x: 'weekday', v: 'weekday' };
const partsDate = (e, t) => {
  if (t !== t || Math.abs(t) > 864e13) erreur(RangeError, 'Invalid time value'); const { d, r, p, nu } = e, c = champs(e, t), R = [], cy = r.hourCycle, h = cy === 'h12' ? c.h % 12 || 12 : cy === 'h11' ? c.h % 12 : cy === 'h24' ? c.h || 24 : c.h, an = c.y > 0 ? c.y : 1 - c.y; let lit = '';
  for (let i = 0; i < p.length; i++) {
    if (p[i] !== '%') { lit += p[i]; continue; } const k = p[++i]; if (k === '%') { lit += '%'; continue; } let v, n = true;
    switch (k) { case 'y': v = String(an); break; case 'Y': v = deux(an % 100); break; case 'd': v = String(c.j); break; case 'D': v = deux(c.j); break; case 'h': v = String(h); break; case 'H': v = deux(h); break; case 'm': v = deux(c.m); break; case 'i': v = String(c.m); break; case 'c': v = deux(c.s); break; case 'k': v = String(c.s); break; case 'n': v = String(c.mo + 1); break; case 'N': v = deux(c.mo + 1); break; case 'f': v = String(c.f).padStart(3, '0').slice(0, r.fractionalSecondDigits); break; default: n = false; if (k === 'p') v = d.ap.split('|')[c.h < 12 ? 0 : 1]; else if (k === 'z') v = nomZone(e, e.z, t, r.timeZoneName || (r.timeStyle === 'full' ? 'long' : 'short')); else if (k === 'e') v = d.e.split('|')[['short', 'long', 'narrow'].indexOf(r.era || 'short') * 2 + (c.y > 0 ? 1 : 0)]; else { const l = noms(d, k); v = l.length === 7 ? l[c.w] : l[c.mo]; } }
    if (lit) { R.push({ type: 'literal', value: lit }); lit = ''; } R.push({ type: TYPES_D[k] || (noms(d, k).length === 7 ? 'weekday' : 'month'), value: n ? enChiffres(v, nu) : v });
  } if (lit) R.push({ type: 'literal', value: lit }); return R;
};
const instant = x => { if (x === undefined) return Date.now(); const t = typeof x === 'object' && x instanceof Date ? x.getTime() : Number(x); return t !== t || Math.abs(t) > 864e13 ? erreur(RangeError, 'Invalid time value') : Math.trunc(t); };
function DateTimeFormat(l, o) { if (!new.target) return new DateTimeFormat(l, o); repli(this, DateTimeFormat, new.target); const e = preparerDate(l, o, 'any', 'date'); e.C = DateTimeFormat; etat.set(this, e); }
const memes = (e, a, b) => { const x = champs(e, a), y = champs(e, b); return x.y === y.y && x.mo === y.mo && x.j === y.j; };
methodes(DateTimeFormat, {
  get format() { const e = de(this, DateTimeFormat); return lie(e, x => { const v = valeur(e, x); return joindre(partsDate(v[0], v[1])); }); }, formatToParts(x) { const v = valeur(de(this, DateTimeFormat), x); return partsDate(v[0], v[1]); }, formatRange(a, b) { return joindre(this.formatRangeToParts(a, b)); },
  formatRangeToParts(a, b) { const e = de(this, DateTimeFormat); if (a === undefined || b === undefined) erreur(TypeError, 'startDate or endDate cannot be undefined'); const g = genre(a); if (g !== genre(b)) erreur(TypeError, 'Both values must be of the same type'); const va = valeur(e, a), vb = valeur(e, b), f_ = va[0]; a = va[1]; b = vb[1]; const x = partsDate(f_, a), y = partsDate(f_, b), P = (l, source) => l.map(q => ({ ...q, source })), sep = [{ type: 'literal', value: e.d.iv.replace(/^\./, ''), source: 'shared' }]; if (joindre(x) === joindre(y)) return P(x, 'shared');
    if (e.r.dateStyle && !e.r.timeStyle && champs(e, a).y !== champs(e, b).y) { const m = lignes(e.d, 'im')[TS.indexOf(e.r.dateStyle)]; if (m) { const [A, s, B] = m.split('|'); return [...P(partsDate({ ...e, p: A }, a), 'startRange'), { type: 'literal', value: s, source: 'shared' }, ...P(partsDate({ ...e, p: B }, b), 'endRange')]; } }
    // Même jour : la date n'est dite qu'une fois. Même année, même mois : la partie commune non plus quand elle est au bout.
    const T = ['hour', 'minute', 'second', 'dayPeriod', 'fractionalSecond'], i = x.findIndex(q => T.includes(q.type)); if (i > 0 && memes(e, a, b)) return [...P(x.slice(0, i), 'shared'), ...P(x.slice(i), 'startRange'), ...sep, ...P(y.slice(i), 'endRange')];
    if (i < 0) { let f = 0; while (f < x.length && f < y.length && x[x.length - 1 - f].value === y[y.length - 1 - f].value) f++; while (f && x[x.length - f].type !== 'literal') f--; const noms_ = x.some(q => q.type === 'month' && !/^\d/.test(q.value)); let g = 0; if (noms_) while (g < x.length - f && x[g].value === y[g].value) g++; while (g && x[g - 1].type !== 'literal') g--; const champ_ = l => l.some(q => q.type !== 'literal'); if (!champ_(x.slice(x.length - f))) f = 0; if (!champ_(x.slice(0, g))) g = 0; if (noms_ && (f || g)) return [...P(x.slice(0, g), 'shared'), ...P(x.slice(g, x.length - f), 'startRange'), ...sep, ...P(y.slice(g, y.length - f), 'endRange'), ...P(x.slice(x.length - f), 'shared')]; }
    return [...P(x, 'startRange'), ...sep, ...P(y, 'endRange')]; },
  resolvedOptions() { const { loc, d, r, z, nu, p } = de(this, DateTimeFormat), R = { locale: loc, calendar: d.ca || 'gregory', numberingSystem: nu, timeZone: z }; if (r.hourCycle) { R.hourCycle = r.hourCycle; R.hour12 = r.hourCycle === 'h12' || r.hourCycle === 'h11'; } if (r.dateStyle || r.timeStyle) { if (r.dateStyle) R.dateStyle = r.dateStyle; if (r.timeStyle) R.timeStyle = r.timeStyle; return R; } const a = (k, l, v) => { if (r[k] !== undefined) R[k] = l.test(p) ? v : r[k]; }; a('weekday', /^$/); a('era', /^$/); a('year', /^$/); if (r.month) R.month = /%N/.test(p) ? '2-digit' : /%n/.test(p) ? 'numeric' : r.month; if (r.day) R.day = /%D/.test(p) ? '2-digit' : 'numeric'; a('dayPeriod', /^$/); if (r.hour) R.hour = /%H/.test(p) ? '2-digit' : 'numeric'; if (r.minute) R.minute = /%m/.test(p) ? '2-digit' : r.minute; if (r.second) R.second = /%c/.test(p) ? '2-digit' : r.second; a('fractionalSecondDigits', /^$/); a('timeZoneName', /^$/); return R; },
});

// — Listes, temps relatif, noms —
function ListFormat(l, o) { if (!new.target) erreur(TypeError, "Constructor Intl.ListFormat requires 'new'"); repli(this, ListFormat, new.target); opt.n = 'ListFormat'; o = objet(o); const [loc, d] = choisir(l); etat.set(this, { C: ListFormat, loc, d, t: opt(o, 'type', ['conjunction', 'disjunction', 'unit'], 'conjunction'), s: opt(o, 'style', ['long', 'short', 'narrow'], 'long') }); }
const partsListe = ({ d, t, s }, l) => { l = [...l]; for (const x of l) if (typeof x !== 'string') erreur(TypeError, 'Iterable yielded ' + String(x) + ' which is not a string'); const q = lignes(d, 'li')[['conjunction', 'disjunction', 'unit'].indexOf(t) * 3 + ['long', 'short', 'narrow'].indexOf(s)].split('|'), n = l.length, R = []; l.forEach((x, i) => { if (i) { let v = n === 2 ? q[0] : i === n - 1 ? q[3] : i === 1 ? q[1] : q[2]; if (d.l.startsWith('es')) { if (/ y $/.test(v) && /^h?i(?!a|e|u)/i.test(x)) v = v.replace(' y ', ' e '); if (/ o $/.test(v) && /^(h?o|8)/i.test(x)) v = v.replace(' o ', ' u '); } R.push({ type: 'literal', value: v }); } R.push({ type: 'element', value: x }); }); return R; };
methodes(ListFormat, { format(l) { return joindre(partsListe(de(this, ListFormat), l === undefined ? [] : l)); }, formatToParts(l) { return partsListe(de(this, ListFormat), l === undefined ? [] : l); }, resolvedOptions() { const e = de(this, ListFormat); return { locale: e.loc, type: e.t, style: e.s }; } });
const UNITES_R = ['year', 'quarter', 'month', 'week', 'day', 'hour', 'minute', 'second'];
function RelativeTimeFormat(l, o) { if (!new.target) erreur(TypeError, "Constructor Intl.RelativeTimeFormat requires 'new'"); repli(this, RelativeTimeFormat, new.target); opt.n = 'RelativeTimeFormat'; o = objet(o); const [loc, d, u] = choisir(l), nu = numerotation(o, u, d); etat.set(this, { C: RelativeTimeFormat, loc: avecNu(loc, u, nu), d, nu, s: opt(o, 'style', ['long', 'short', 'narrow'], 'long'), n: opt(o, 'numeric', ['always', 'auto'], 'always'), F: { d, nu, r: preparerNombre(l).r } }); }
const partsRelatif = (e, v, u) => {
  v = Number(v); if (!Number.isFinite(v)) erreur(RangeError, 'Invalid time value'); u = `${u}`.replace(/s$/, ''); const k = UNITES_R.indexOf(u); if (k < 0) erreur(RangeError, 'Invalid unit argument for format() \'' + u + "'"); const { d } = e, l = d.r.split('\n\n')[k].split('\n')[['long', 'short', 'narrow'].indexOf(e.s)].split('|'); if (e.n === 'auto' && Number.isInteger(v) && Math.abs(v) <= 2) { const s = l[4 + v]; if (s) return [{ type: 'literal', value: s }]; }
  const passe = v < 0 || Object.is(v, -0), n = partsNombre(e.F, Math.abs(v)), i = n.filter(p => p.type === 'integer').map(p => p.value).join('').replace(/\D/g, '') || '0', c = CHIFFRES[e.nu] ? pluriel({ d, r: e.F.r }, Math.abs(v)) : categorie(d, i, (n.find(p => p.type === 'fraction') || {}).value), t = gabarit(l[passe ? 0 : 1], d, c), j = t.indexOf('0'); if (j < 0) return [{ type: 'literal', value: t }]; const R = []; if (j) R.push({ type: 'literal', value: t.slice(0, j) }); for (const p of n) R.push({ ...p, unit: u }); if (j + 1 < t.length) R.push({ type: 'literal', value: t.slice(j + 1) }); return R;
};
methodes(RelativeTimeFormat, { format(v, u) { return joindre(partsRelatif(de(this, RelativeTimeFormat), v, u)); }, formatToParts(v, u) { return partsRelatif(de(this, RelativeTimeFormat), v, u); }, resolvedOptions() { const e = de(this, RelativeTimeFormat); return { locale: e.loc, style: e.s, numeric: e.n, numberingSystem: e.nu }; } });
function DisplayNames(l, o) { if (!new.target) erreur(TypeError, "Constructor Intl.DisplayNames requires 'new'"); repli(this, DisplayNames, new.target); opt.n = 'DisplayNames'; const [loc, d] = choisir(l); if (o === undefined) erreur(TypeError, 'Required option "type" must not be undefined'); o = objet(o); opt(o, 'localeMatcher', ['lookup', 'best fit']); const t = opt(o, 'type', ['language', 'region', 'script', 'currency', 'calendar', 'dateTimeField']); if (t === undefined) erreur(TypeError, 'Required option "type" must not be undefined'); etat.set(this, { C: DisplayNames, loc, d, t, s: opt(o, 'style', ['narrow', 'short', 'long'], 'long'), f: opt(o, 'fallback', ['code', 'none'], 'code'), ld: opt(o, 'languageDisplay', ['dialect', 'standard'], 'dialect') }); }
const nomDe = (d, k, liste, c) => { const m = d['_D' + k] || (d['_D' + k] = new Map(d[k].split('|').map((v, i) => [TETE[liste].split(' ')[i], v]))); return m.get(c); };
methodes(DisplayNames, {
  of(c) {
    const { d, t, f, ld, s } = de(this, DisplayNames); c = `${c}`; let v; const faux = () => erreur(RangeError, 'Invalid argument to Intl.DisplayNames.prototype.of');
    if (t === 'region') { if (!/^([a-z]{2}|\d{3})$/i.test(c)) faux(); c = c.toUpperCase(); v = nomDe(d, 'nr', 'regions', c); } else if (t === 'script') { if (!/^[a-z]{4}$/i.test(c)) faux(); c = c[0].toUpperCase() + c.slice(1).toLowerCase(); v = nomDe(d, 'ns', 'ecritures', c); } else if (t === 'currency') { if (!/^[a-z]{3}$/i.test(c)) faux(); c = c.toUpperCase(); const m = monnaie(d, c); v = m[1] === c && m[3] === c ? undefined : s === 'long' ? m[3] : s === 'narrow' ? m[2] : m[1]; }
    else if (t === 'language') { if (!/^([a-z]{2,3}|[a-z]{5,8})(-[a-z]{4})?(-([a-z]{2}|\d{3}))?(-([a-z\d]{5,8}|\d[a-z\d]{3}))*$/i.test(c)) faux(); const va = c.toLowerCase().split('-').slice(1).filter(x => x.length > 4 || /^\d/.test(x) && x.length === 4); if (new Set(va).size !== va.length) faux(); let e; try { e = etiquette(c); } catch { faux(); } c = ecrire(e); const n = x => nomDe(d, 'nl', 'langues', x); v = ld === 'dialect' ? n(c) : undefined; if (!v) { v = n(e.l); const p = []; if (e.s) { const x = ld === 'dialect' && n(e.l + '-' + e.s); if (x) v = x; else p.push(nomDe(d, 'ns', 'ecritures', e.s) || e.s); } if (e.r) p.push(nomDe(d, 'nr', 'regions', e.r) || e.r); if (v && p.length) { const z = d.l.slice(0, 2); v += z === 'zh' || z === 'ja' ? (z === 'ja' ? ' (' : '（') + p.join(', ') + (z === 'ja' ? ')' : '）') : (z === 'ko' ? '(' : ' (') + p.join(', ') + ')'; } } }
    return v || (f === 'code' ? c : undefined);
  }, resolvedOptions() { const e = de(this, DisplayNames), R = { locale: e.loc, style: e.s, type: e.t, fallback: e.f }; if (e.t === 'language') R.languageDisplay = e.ld; return R; },
});

// — Ordre alphabétique : lettre, puis accent, puis casse —
const PONCT = '\t\n\v\f\r\x85\u2028\u2029 _‾-‐‑‒–—,;:!¡?¿.…·\'‘’‚"“”„«»‹›()[]{}§¶@*/\\&#%‰†‡•`´˜^¯¨°©®+±÷×<=>|¦~¤¢$£¥€', POIDS = new Map([...PONCT].map((c, i) => [c, i + 1]));
const REGLES = { sv: 'å=z1 ä=z2 ö=z3 æ=z2 ø=z3', fi: 'å=z1 ä=z2 ö=z3 æ=z2 ø=z3', da: 'æ=z1 ä=z1 ø=z2 ö=z2 å=z3', nb: 'æ=z1 ä=z1 ø=z2 ö=z2 å=z3', es: 'ñ=n1', pl: 'ą=a1 ć=c1 ę=e1 ł=l1 ń=n1 ó=o1 ś=s1 ź=z1 ż=z2', cs: 'č=c1 ř=r1 š=s1 ž=z1', sk: 'ä=a1 č=c1 ô=o1 š=s1 ž=z1', hr: 'č=c1 ć=c2 đ=d2 š=s1 ž=z1', hu: 'ö=o1 ő=o1 ü=u1 ű=u1', ro: 'ă=a1 â=a2 î=i1 ș=s1 ş=s1 ț=t1 ţ=t1', tr: 'ç=c1 ğ=g1 ı=h1 ö=o1 ş=s1 ü=u1' };
const DEPLIE = { 'ß': 'ss', 'æ': 'ae', 'œ': 'oe', 'ø': 'o', 'đ': 'd', 'ł': 'l', 'ı': 'i', 'þ': 'th', 'ð': 'd', 'ŋ': 'n' };
const cleDe = (e, s) => {
  const P = [], A = [], C = [], T = e.taille; s = s.normalize('NFC');
  const lettre = (c, maj, acc) => { P.push(c); A.push(acc); C.push(maj); };
  for (let i = 0; i < s.length;) {
    const k = s.codePointAt(i), c = String.fromCodePoint(k); if (k > 47 && k < 58) { if (e.num) { let j = i; while (j < s.length && s.charCodeAt(j) > 47 && s.charCodeAt(j) < 58) j++; const t = s.slice(i, j).replace(/^0+(?=.)/, ''); lettre(200 + t.length, 0, 0); for (const x of t) lettre(200 + +x, 0, 0); i = j; continue; } lettre(200 + k - 48, 0, 0); i++; continue; }
    i += c.length; if (k > 96 && k < 123) { lettre(1000 + (k - 97) * 8, 0, 0); continue; } if (k > 64 && k < 91) { lettre(1000 + (k - 65) * 8, 1, 0); continue; } const w = POIDS.get(c); if (w) { if (!e.ign) lettre(w + 10, 0, 0); continue; } if (k < 32) continue;
    const b = c.toLowerCase(), maj = b !== c ? 1 : 0; if (T && T[b]) { lettre(1000 + (T[b].charCodeAt(0) - 97) * 8 + +T[b][1], maj, 0); continue; } const x = DEPLIE[b]; if (x) { [...x].forEach(y => lettre(1000 + (y.charCodeAt(0) - 97) * 8, maj, 99)); continue; }
    const f = b.normalize('NFD'); let acc = 0; const q = f.codePointAt(0); for (const y of f.slice(String.fromCodePoint(q).length)) acc = acc * 64 + (y.codePointAt(0) & 63) + 1; if (q > 0x2FF && q < 0x370) { if (A.length) A[A.length - 1] += q & 63; continue; } lettre(q > 96 && q < 123 ? 1000 + (q - 97) * 8 : 2000 + q, maj, acc);
  } return [P, A, C];
};
const ordre = (a, b) => { const n = Math.min(a.length, b.length); for (let i = 0; i < n; i++) if (a[i] !== b[i]) return a[i] < b[i] ? -1 : 1; return a.length - b.length; }, sg = x => x < 0 ? -1 : x > 0 ? 1 : 0;
const comparer = (e, a, b) => { if (a === b) return 0; const x = cleDe(e, a), y = cleDe(e, b); let r = ordre(x[0], y[0]); if (!r && e.s !== 'base' && e.s !== 'case') r = ordre(x[1], y[1]); if (!r && (e.s === 'variant' || e.s === 'case')) { r = ordre(x[2], y[2]); if (e.cf === 'upper') r = -r; } return sg(r); };
const preparerOrdre = (l, o) => { opt.n = 'Collator'; o = objet(o); const [loc, d, u] = choisir(l), k = d.l.split('-')[0], t = REGLES[k]; if (t && !d._tl) d._tl = Object.fromEntries(t.split(' ').map(x => x.split('='))); opt(o, 'localeMatcher', ['lookup', 'best fit']); return { loc, d, taille: d._tl, usage: opt(o, 'usage', ['sort', 'search'], 'sort'), s: opt(o, 'sensitivity', ['base', 'accent', 'case', 'variant'], 'variant'), ign: o.ignorePunctuation === undefined ? k === 'th' : !!o.ignorePunctuation, num: o.numeric === undefined ? u.kn === '' || u.kn === 'true' : !!o.numeric, cf: opt(o, 'caseFirst', ['upper', 'lower', 'false'], u.kf || (k === 'da' ? 'upper' : 'false')) }; };
function Collator(l, o) { if (!new.target) return new Collator(l, o); repli(this, Collator, new.target); const e = preparerOrdre(l, o); e.C = Collator; etat.set(this, e); }
methodes(Collator, { get compare() { const e = de(this, Collator); return lie(e, (a, b) => comparer(e, String(a), String(b))); }, resolvedOptions() { const e = de(this, Collator); return { locale: e.loc, usage: e.usage, sensitivity: e.s, ignorePunctuation: e.ign, collation: 'default', numeric: e.num, caseFirst: e.cf }; } });

// — Découpage du texte —
function Segmenter(l, o) { if (!new.target) erreur(TypeError, "Constructor Intl.Segmenter requires 'new'"); repli(this, Segmenter, new.target); opt.n = 'Segmenter'; o = objet(o); const [loc, d] = choisir(l); opt(o, 'localeMatcher', ['lookup', 'best fit']); etat.set(this, { C: Segmenter, loc, d, g: opt(o, 'granularity', ['grapheme', 'word', 'sentence'], 'grapheme') }); }
const COLLE = /^[\p{M}\u200d\u200c\ufe0f\u{1f3fb}-\u{1f3ff}\u{e0020}-\u{e007f}]$/u, IMAGE = /^\p{Extended_Pictographic}$/u, DRAPEAU = /^[\u{1f1e6}-\u{1f1ff}]$/u;
const graphemes = s => { const R = []; let i = 0; while (i < s.length) { let c = String.fromCodePoint(s.codePointAt(i)), j = i + c.length; if (c === '\r' && s[j] === '\n') j++; else if (c > '\x1f') { const dr = DRAPEAU.test(c); let img = IMAGE.test(c), zw = false; if (dr && j < s.length) { const d = String.fromCodePoint(s.codePointAt(j)); if (DRAPEAU.test(d)) j += d.length; } while (j < s.length) { const k = s.charCodeAt(j); if (k < 0x300) break; const d = String.fromCodePoint(s.codePointAt(j)), a = c.charCodeAt(0), L = k >= 0x1100 && k < 0x1200; if (COLLE.test(d) || zw && img && IMAGE.test(d) || L && (a >= 0x1100 && a < 0x1200 || a >= 0xAC00 && a < 0xD7A4) && (k >= 0x1160 || a < 0x1160)) { zw = d === '\u200d'; j += d.length; } else break; } } R.push([i, j]); i = j; } return R; };
const LET = /^[\p{L}\p{N}\p{M}_]$/u, CJK = /^[\p{Script=Han}\p{Script=Hiragana}]$/u, KATA = /^[\p{Script=Katakana}ー]$/u;
const mots = s => { const G = graphemes(s), R = [], k = ([a, b]) => { const c = String.fromCodePoint(s.codePointAt(a)); return /^\s$/.test(c) ? c === ' ' ? 's' : 'o' : CJK.test(c) ? 'c' : KATA.test(c) ? 'k' : LET.test(c) ? /^\p{N}$/u.test(c) ? 'n' : 'l' : 'o'; }; for (let i = 0; i < G.length;) { const t = k(G[i]); let j = i + 1; if (t === 's' || t === 'k') while (j < G.length && k(G[j]) === t) j++; else if (t === 'l' || t === 'n') while (j < G.length) { const u = k(G[j]); if (u === 'l' || u === 'n') { j++; continue; } const c = s.slice(...G[j]), a = k(G[j - 1]), b = j + 1 < G.length ? k(G[j + 1]) : ''; if (a === 'l' && b === 'l' && /^['’.·:]$/.test(c) || a === 'n' && b === 'n' && /^[.,;'’]$/.test(c)) { j += 2; continue; } break; } R.push([G[i][0], G[j - 1][1], 'lnck'.includes(t)]); i = j; } return R; };
const phrases = s => { const R = [], x = /[^]*?(?:[.!?…]+["'”’»)\]]*(?:\s+(?=[^\p{Ll}\s])|\s*$)|[。！？]+[」』”’）]*|[\n\r\u2029]+|$)/gu; let m; while (x.lastIndex < s.length && (m = x.exec(s))) { if (!m[0]) break; R.push([m.index, m.index + m[0].length]); } return R; };
class Segments { constructor(c, s, l, g) { if (c !== CLE) erreur(TypeError, 'Illegal constructor'); etat.set(this, { s, l, g }); } containing(i) { const { s, l, g } = etat.get(this); i = Math.trunc(+i || 0); if (i < 0 || i >= s.length) return undefined; const x = l.find(q => i < q[1]); return segment(s, x, g); } *[Symbol.iterator]() { const { s, l, g } = etat.get(this); for (const x of l) yield segment(s, x, g); } }
const segment = (s, [a, b, m], g) => { const r = { segment: s.slice(a, b), index: a, input: s }; if (g === 'word') r.isWordLike = m; return r; };
methodes(Segmenter, { segment(s) { const { g } = de(this, Segmenter); s = String(s); return new Segments(CLE, s, g === 'word' ? mots(s) : g === 'sentence' ? phrases(s) : graphemes(s), g); }, resolvedOptions() { const e = de(this, Segmenter); return { locale: e.loc, granularity: e.g }; } });

// — Durées —
const DUREES = ['years', 'months', 'weeks', 'days', 'hours', 'minutes', 'seconds', 'milliseconds', 'microseconds', 'nanoseconds'];
function DurationFormat(l, o) { if (!new.target) erreur(TypeError, "Constructor Intl.DurationFormat requires 'new'"); repli(this, DurationFormat, new.target); opt.n = 'DurationFormat'; o = objet(o); const [loc, d, u] = choisir(l); opt(o, 'localeMatcher', ['lookup', 'best fit']); const s = opt(o, 'style', ['long', 'short', 'narrow', 'digital'], 'short'), e = { C: DurationFormat, loc, d, l, s, nu: numerotation(o, u, d), u: {}, a: {} }; e.loc = avecNu(loc, u, e.nu); let avant = ''; for (const k of DUREES) { const i = DUREES.indexOf(k); let v = opt(o, k, i < 4 ? ['long', 'short', 'narrow'] : i < 7 ? ['long', 'short', 'narrow', 'numeric', '2-digit'] : ['long', 'short', 'narrow', 'numeric']), aff = 'always'; if (v === undefined) { if (s === 'digital') { if (i < 4 || i > 6) aff = 'auto'; v = i < 4 ? 'short' : 'numeric'; } else if (/numeric|2-digit/.test(avant)) { if (i < 7) aff = 'always'; else aff = 'auto'; v = 'numeric'; } else { aff = 'auto'; v = s; } } if (/numeric|2-digit/.test(avant) && (k === 'minutes' || k === 'seconds')) v = '2-digit'; e.u[k] = v; e.a[k] = opt(o, k + 'Display', ['auto', 'always'], aff); avant = v; } e.f = ent(o, 'fractionalDigits', 0, 9); etat.set(this, e); }
// Un objet ou un texte ISO 8601 → les dix champs, entiers, de même signe et bornés.
const enDuree = x => {
  if (typeof x === 'string') x = globalThis.Temporal.Duration.from(x);
  if (typeof x !== 'object' || !x) erreur(TypeError, 'Invalid duration'); const r = {}; let un = false, moins = false, plus = false;
  for (const k of ['days', 'hours', 'microseconds', 'milliseconds', 'minutes', 'months', 'nanoseconds', 'seconds', 'weeks', 'years']) { const v = x[k]; if (v === undefined) { r[k] = 0; continue; } const n = +v; if (!Number.isInteger(n)) erreur(RangeError, 'Invalid duration field ' + k); un = true; r[k] = n + 0; if (n < 0) moins = true; else if (n > 0) plus = true; }
  if (!un) erreur(TypeError, 'Invalid duration'); if (moins && plus) erreur(RangeError, 'Invalid duration: mixed signs');
  const s = BigInt(r.days) * 86400000000000n + BigInt(r.hours) * 3600000000000n + BigInt(r.minutes) * 60000000000n + BigInt(r.seconds) * 1000000000n + BigInt(r.milliseconds) * 1000000n + BigInt(r.microseconds) * 1000n + BigInt(r.nanoseconds);
  if (['years', 'months', 'weeks'].some(k => Math.abs(r[k]) >= 4294967296) || (s < 0n ? -s : s) >= 9007199254740992000000000n) erreur(RangeError, 'Invalid duration: out of range');
  return r;
};
const partsDuree = (e, x) => {
  x = enDuree(x); const G = []; let num = null, neg = DUREES.some(k => x[k] < 0), fait = false; const v = k => Math.abs(Number(x[k] || 0));
  for (let i = 0; i < 10; i++) { const k = DUREES[i], u = e.u[k], q = k.slice(0, -1); let n = v(k), o = {}, fin = false; if (i >= 6 && i < 9 && e.u[DUREES[i + 1]] === 'numeric') { for (let j = i + 1, m = 1e-3; j < 10; j++, m /= 1e3) n += v(DUREES[j]) * m; n = +n.toFixed(9); fin = true; o = { minimumFractionDigits: e.f || 0, maximumFractionDigits: e.f === undefined ? 9 : e.f, roundingMode: 'trunc' }; }
    const mini = num && k === 'minutes' && (v('seconds') || e.a.seconds === 'always'); if (n || e.a[k] === 'always' || mini) { const s = neg && !fait; if (n || s) fait = fait || s; const c = u === 'numeric' || u === '2-digit', F = new NumberFormat(e.l, { numberingSystem: e.nu, ...o, ...(c ? { useGrouping: false, minimumIntegerDigits: u === '2-digit' ? 2 : 1 } : { style: 'unit', unit: q, unitDisplay: u }) }), p = F.formatToParts(s ? -n || -0 : n).map(z => ({ ...z, unit: q })); if (num && c) num.push({ type: 'literal', value: ':' }, ...p); else { G.push(p); num = c ? p : null; } } if (fin) break; }
  const l = partsListe({ d: e.d, t: 'unit', s: e.s === 'digital' ? 'short' : e.s }, G.map(() => '')); let i = 0; return l.flatMap(p => p.type === 'element' ? G[i++] : [p]);
};
methodes(DurationFormat, { format(x) { return joindre(partsDuree(de(this, DurationFormat), x)); }, formatToParts(x) { return partsDuree(de(this, DurationFormat), x); }, resolvedOptions() { const e = de(this, DurationFormat), R = { locale: e.loc, numberingSystem: e.nu, style: e.s }; for (const k of DUREES) { R[k] = e.u[k]; R[k + 'Display'] = e.a[k]; } if (e.f !== undefined) R.fractionalDigits = e.f; return R; } });

// — Locale —
const PROBABLES = 'en-Latn-US fr-Latn-FR de-Latn-DE es-Latn-ES it-Latn-IT pt-Latn-BR nl-Latn-NL sv-Latn-SE da-Latn-DK nb-Latn-NO no-Latn-NO nn-Latn-NO fi-Latn-FI pl-Latn-PL cs-Latn-CZ sk-Latn-SK hu-Latn-HU ro-Latn-RO bg-Cyrl-BG hr-Latn-HR sr-Cyrl-RS sl-Latn-SI uk-Cyrl-UA ru-Cyrl-RU be-Cyrl-BY el-Grek-GR tr-Latn-TR ja-Jpan-JP ko-Kore-KR zh-Hans-CN ar-Arab-EG he-Hebr-IL fa-Arab-IR ur-Arab-PK hi-Deva-IN bn-Beng-BD ta-Taml-IN te-Telu-IN id-Latn-ID ms-Latn-MY vi-Latn-VN th-Thai-TH ca-Latn-ES eu-Latn-ES gl-Latn-ES cy-Latn-GB ga-Latn-IE et-Latn-EE lv-Latn-LV lt-Latn-LT is-Latn-IS mt-Latn-MT sq-Latn-AL mk-Cyrl-MK bs-Latn-BA ka-Geor-GE hy-Armn-AM az-Latn-AZ kk-Cyrl-KZ uz-Latn-UZ sw-Latn-TZ af-Latn-ZA zu-Latn-ZA fil-Latn-PH'.split(' ').map(x => x.split('-'));
const maxi = t => { if (t.l === 'zh' && !t.s && ['TW', 'HK', 'MO'].includes(t.r)) return { ...t, s: 'Hant' }; if (t.l === 'zh' && t.s === 'Hant' && !t.r) return { ...t, r: 'TW' }; const p = PROBABLES.find(x => x[0] === t.l) || (t.l === 'und' ? PROBABLES.find(x => (!t.r || x[2] === t.r) && (!t.s || x[1] === t.s)) || PROBABLES[0] : null); return p ? { ...t, l: t.l === 'und' ? p[0] : t.l, s: t.s || p[1], r: t.r || p[2] } : t; };
class Locale {
  #t; constructor(s, o = undefined) {
    repli(this, Locale, new.target);
    if (typeof s !== 'string' && !(s && typeof s === 'object')) erreur(TypeError, 'First argument to Intl.Locale constructor can\'t be empty or missing');
    opt.n = 'Locale';
    let tag = `${s}`;
    o = objet(o);
    const t = etiquette(tag);
    const lire = (k, x) => { const v = opt(o, k); if (v === undefined) return v; const b = v.toLowerCase(); if (!x.test(b)) faux(); return b; };
    const l = lire('language', LANGUE), e = lire('script', ECRITURE), r = lire('region', REGION);
    let v = opt(o, 'variants');
    if (v !== undefined) { v = v.toLowerCase().split('-'); if (v.some((x, i) => !VARIANTE.test(x) || v.indexOf(x) !== i)) faux(); }
    if (l || e || r || v) {
      const n = aliaser({ l: l || t.l, s: e || (t.s || '').toLowerCase(), r: r || (t.r || '').toLowerCase(), v: v || t.v.split('-').slice(1) });
      Object.assign(t, { l: n.l, s: majuscule(n.s) || undefined, r: n.r ? n.r.toUpperCase() : undefined, v: n.v.map((x) => '-' + x).join('') });
    }
    const mot = (cle, v) => { if (v !== undefined) t.u[cle] = motCle(cle, v); };
    mot('ca', lire('calendar', TYPE));
    mot('co', lire('collation', TYPE));
    let j = opt(o, 'firstDayOfWeek');
    if (j !== undefined) { j = j.toLowerCase(); j = { 0: 'sun', 1: 'mon', 2: 'tue', 3: 'wed', 4: 'thu', 5: 'fri', 6: 'sat', 7: 'sun' }[j] || j; if (!TYPE.test(j)) faux(); mot('fw', j); }
    mot('hc', opt(o, 'hourCycle', ['h11', 'h12', 'h23', 'h24']));
    mot('kf', opt(o, 'caseFirst', ['upper', 'lower', 'false']));
    const num = o.numeric;
    if (num !== undefined) t.u.kn = num ? '' : 'false';
    mot('nu', lire('numberingSystem', TYPE));
    this.#t = t;
  }
  static etiquetteDe(x) { return #t in x ? ecrire(x.#t) : String(x); }
  toString() { return ecrire(this.#t); } get baseName() { return ecrire({ ...this.#t, e: [], x: '' }, true); } get language() { return this.#t.l; } get script() { return this.#t.s; } get region() { return this.#t.r; } get calendar() { return this.#t.u.ca; } get collation() { return this.#t.u.co; } get numberingSystem() { return this.#t.u.nu; } get hourCycle() { return this.#t.u.hc; } get caseFirst() { return this.#t.u.kf; } get numeric() { const k = this.#t.u.kn; return k === '' || k === 'true'; } get firstDayOfWeek() { return this.#t.u.fw; } get variants() { return this.#t.v.slice(1) || undefined; }
  maximize() { return new Locale(ecrire(maxi(this.#t))); } minimize() { const t = this.#t, m = maxi(t), k = x => ecrire({ ...x, u: {}, e: [], x: '' }), c = k(m); for (const e of [{ l: m.l }, { l: m.l, r: m.r }, { l: m.l, s: m.s }]) if (k(maxi({ v: '', ...e })) === k({ ...m, v: '' })) return new Locale(ecrire({ ...t, s: undefined, r: undefined, ...e })); return new Locale(ecrire(m)); }
  #d() { const k = trouver(this.#t); return k ? donnees(k) : donnees('en'); }
  getTextInfo() { return { direction: ['ar', 'he', 'fa', 'ur', 'yi', 'ps', 'dv', 'ckb', 'sd', 'ug'].includes(this.#t.l) || ['Arab', 'Hebr'].includes(this.#t.s) ? 'rtl' : 'ltr' }; } getWeekInfo() { const w = this.#d().wk || '167', r = maxi(this.#t).r, lundi = this.#t.u.fw; return { firstDay: lundi ? { mon: 1, tue: 2, wed: 3, thu: 4, fri: 5, sat: 6, sun: 7 }[lundi] : ['US', 'CA', 'JP', 'KR', 'TW', 'HK', 'IL', 'BR', 'MX', 'IN', 'ZA', 'PT', 'TH', 'ID', 'CO', 'PE', 'VE', 'PH'].includes(r) ? 7 : +w[0], weekend: [+w[1], +w[2]] }; }
  getHourCycles() { return this.#t.u.hc ? [this.#t.u.hc] : [this.#d().hc]; } getCalendars() { return [this.#t.u.ca || 'gregory']; } getCollations() { return [this.#t.u.co || 'emoji', 'eor']; } getNumberingSystems() { return [this.#t.u.nu || this.#d().nu || 'latn']; } getTimeZones() { return this.#t.r ? [] : undefined; }
} Object.defineProperty(Locale.prototype, Symbol.toStringTag, { value: 'Intl.Locale', configurable: true });
ETIQUETTE = Locale.etiquetteDe;
delete Locale.etiquetteDe;

const Intl = {}; for (const [k, v] of Object.entries({ getCanonicalLocales(l) { return canons(l); }, supportedValuesOf(k) { k = `${k}`; switch (k) { case 'calendar': return ['gregory']; case 'collation': return ['emoji', 'eor']; case 'currency': return TETE.monnaies.split(' '); case 'numberingSystem': return [...Object.keys(CHIFFRES), 'hanidec', 'latn'].sort(); case 'timeZone': return TETE.fuseaux.split(' '); case 'unit': return [...UNITES_OK]; } erreur(RangeError, 'Invalid key : ' + k); }, DateTimeFormat, NumberFormat, Collator, PluralRules, RelativeTimeFormat, ListFormat, Locale, DisplayNames, Segmenter, DurationFormat })) Object.defineProperty(Intl, k, { value: v, writable: true, configurable: true });
Object.defineProperty(Intl, Symbol.toStringTag, { value: 'Intl', configurable: true });
// Méthodes des types de base : un format gardé par (langue, options).
const caches = new Map(), garde = (g, l, o, f) => { let k; if (o === undefined || Object.getPrototypeOf(o) === Object.prototype) k = g + '|' + (l === undefined ? '' : typeof l === 'string' ? l : null) + '|' + (o ? JSON.stringify(o) : ''); if (!k || l !== undefined && typeof l !== 'string') return f(); let v = caches.get(k); if (!v) { v = f(); if (caches.size > 60) caches.clear(); caches.set(k, v); } return v; };
return { Intl, date: (t, l, o, a, b) => t !== t ? 'Invalid Date' : joindre(partsDate(garde('d' + a + b, l, o, () => preparerDate(l, o, a, b)), t)), nombre: (x, l, o) => joindre(partsNombre(garde('n', l, o, () => preparerNombre(l, o)), x)), comparer: (a, b, l, o) => comparer(garde('c', l, o, () => preparerOrdre(l, o)), a, b), casse: (s, l, haut) => { const t = canons(l)[0] || defaut(); if (/^(tr|az)\b/.test(t)) s = haut ? s.replace(/i/g, 'İ') : s.replace(/I\u0307|İ/g, 'i').replace(/I/g, 'ı'); return haut ? s.toUpperCase() : s.toLowerCase(); } };
