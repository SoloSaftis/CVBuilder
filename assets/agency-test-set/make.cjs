#!/usr/bin/env node
// The agency test set (#200): five made-up agency house styles (T1-T5) and ten made-up candidates.
// Every name, person, colour and logo here is invented. Each style follows the *pattern* of a kind
// of Norwegian staffing agency's client CV, never its template, name, logo or colours.
//
// Run from the repository root: node assets/agency-test-set/make.cjs
// It writes logos/*.png, designs/*.cvdesign.json and candidates/*.json. The PDF and Word reference
// copies are written by the Rust test (cargo test -p cv-core --test agency -- --ignored).
'use strict';
const fs = require('fs');
const path = require('path');
const zlib = require('zlib');

const ROOT = __dirname;
const NOTE = 'Fiktivt testsett for CVBuilder: mønster, ikke byråets mal. Alle navn, personer, farger og logoer er oppdiktet.';

// ---------- placeholder logos: a grey rounded box with "LOGO" and the made-up name ----------

// A 5 × 7 pixel font, capitals only.
const FONT = {
  A: ['01110', '10001', '10001', '11111', '10001', '10001', '10001'],
  B: ['11110', '10001', '10001', '11110', '10001', '10001', '11110'],
  C: ['01111', '10000', '10000', '10000', '10000', '10000', '01111'],
  D: ['11110', '10001', '10001', '10001', '10001', '10001', '11110'],
  E: ['11111', '10000', '10000', '11110', '10000', '10000', '11111'],
  F: ['11111', '10000', '10000', '11110', '10000', '10000', '10000'],
  G: ['01111', '10000', '10000', '10011', '10001', '10001', '01111'],
  H: ['10001', '10001', '10001', '11111', '10001', '10001', '10001'],
  I: ['11111', '00100', '00100', '00100', '00100', '00100', '11111'],
  J: ['00111', '00010', '00010', '00010', '00010', '10010', '01100'],
  K: ['10001', '10010', '10100', '11000', '10100', '10010', '10001'],
  L: ['10000', '10000', '10000', '10000', '10000', '10000', '11111'],
  M: ['10001', '11011', '10101', '10101', '10001', '10001', '10001'],
  N: ['10001', '11001', '10101', '10011', '10001', '10001', '10001'],
  O: ['01110', '10001', '10001', '10001', '10001', '10001', '01110'],
  P: ['11110', '10001', '10001', '11110', '10000', '10000', '10000'],
  Q: ['01110', '10001', '10001', '10001', '10101', '10010', '01101'],
  R: ['11110', '10001', '10001', '11110', '10100', '10010', '10001'],
  S: ['01111', '10000', '10000', '01110', '00001', '00001', '11110'],
  T: ['11111', '00100', '00100', '00100', '00100', '00100', '00100'],
  U: ['10001', '10001', '10001', '10001', '10001', '10001', '01110'],
  V: ['10001', '10001', '10001', '10001', '10001', '01010', '00100'],
  W: ['10001', '10001', '10001', '10101', '10101', '10101', '01010'],
  X: ['10001', '10001', '01010', '00100', '01010', '10001', '10001'],
  Y: ['10001', '10001', '01010', '00100', '00100', '00100', '00100'],
  Z: ['11111', '00001', '00010', '00100', '01000', '10000', '11111'],
  ' ': ['00000', '00000', '00000', '00000', '00000', '00000', '00000'],
};

function crc32(buf) {
  let c = ~0;
  for (const b of buf) {
    c ^= b;
    for (let k = 0; k < 8; k++) c = c & 1 ? (c >>> 1) ^ 0xedb88320 : c >>> 1;
  }
  return ~c >>> 0;
}

function chunk(type, data) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length);
  const body = Buffer.concat([Buffer.from(type, 'ascii'), data]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(body));
  return Buffer.concat([len, body, crc]);
}

/** An RGBA picture as a PNG file. */
function png(w, h, px) {
  const raw = Buffer.alloc((w * 4 + 1) * h);
  for (let y = 0; y < h; y++) {
    raw[y * (w * 4 + 1)] = 0;
    px.copy(raw, y * (w * 4 + 1) + 1, y * w * 4, (y + 1) * w * 4);
  }
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(w, 0);
  ihdr.writeUInt32BE(h, 4);
  ihdr[8] = 8;
  ihdr[9] = 6;
  return Buffer.concat([Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]), chunk('IHDR', ihdr), chunk('IDAT', zlib.deflateSync(raw, { level: 9 })), chunk('IEND', Buffer.alloc(0))]);
}

function hex(c) {
  return [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16));
}

/** The placeholder logo: 480 × 120, a rounded grey box, "LOGO" in the accent colour and the name. */
function logo(name, accent) {
  const w = 480, h = 120, r = 18;
  const px = Buffer.alloc(w * h * 4);
  const set = (x, y, [cr, cg, cb], a = 255) => {
    if (x < 0 || y < 0 || x >= w || y >= h) return;
    const i = (y * w + x) * 4;
    px[i] = cr; px[i + 1] = cg; px[i + 2] = cb; px[i + 3] = a;
  };
  const grey = [226, 228, 231], edge = [150, 155, 162];
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const dx = Math.max(r - x, x - (w - 1 - r), 0), dy = Math.max(r - y, y - (h - 1 - r), 0);
      const d = Math.hypot(dx, dy);
      if (d <= r) set(x, y, d > r - 3 ? edge : grey);
    }
  }
  const text = (s, x0, y0, scale, colour) => {
    let x = x0;
    for (const ch of s.toUpperCase()) {
      const g = FONT[ch] || FONT[' '];
      for (let gy = 0; gy < 7; gy++) for (let gx = 0; gx < 5; gx++) if (g[gy][gx] === '1') for (let sy = 0; sy < scale; sy++) for (let sx = 0; sx < scale; sx++) set(x + gx * scale + sx, y0 + gy * scale + sy, colour);
      x += 6 * scale;
    }
  };
  text('LOGO', 28, 22, 7, hex(accent));
  const words = name.toUpperCase();
  const scale = Math.max(2, Math.min(4, Math.floor((w - 56) / (words.length * 6))));
  text(words, 28, 22 + 7 * 7 + 14, scale, [60, 64, 72]);
  return png(w, h, px);
}

// ---------- the five house styles ----------

const base = {
  format: 'cvbuilder-design/2', credit: '', body_font: 'Calibri', head_font: 'Calibri', size: 10.5, name_size: 24, name_bold: true, name_upper: false, name_spacing: 0,
  muted: '#5B6270', header_align: 'left', header_fill: null, header_text: null, heading_style: 'rule', heading_fill: null, heading_upper: true, heading_small_caps: false,
  heading_spacing: 0.5, heading_size: 11, date_style: 'right', company_italic: false, gap: 1.0, category: 'naeringsliv',
};

const contact = (person, title, phone, email, web) => ({ person, title, phone, email, web });

const STYLES = [
  {
    file: 't1-kvartsfjell', name: 'Kvartsfjell Bemanning AS', logo_place: 'top-left', accent: '#2E3440',
    design: { name: 'T1 Kvartsfjell Bemanning – kandidatpresentasjon', description: 'Generalist: kandidatpresentasjon med konsulentens vurdering først. ' + NOTE, ink: '#1F232B', rule: '#D08C2E', heading_style: 'rule' },
    contact: contact('Mari Lundeby', 'Seniorkonsulent', '+47 400 00 101', 'mari.lundeby@kvartsfjell.example', 'kvartsfjell.example'),
    label: 'Presentert av', lock: { fonts: true, colours: true, layout: false },
    section_order: ['vurdering', 'skills', 'experience', 'education', 'certifications', 'languages', 'referanser'],
    default_sections: [{ id: 'vurdering', title: 'Konsulentens vurdering' }, { id: 'referanser', title: 'Referanser' }],
  },
  {
    file: 't2-lynvik', name: 'Lynvik Personell AS', logo_place: 'top-left', accent: '#1F6F5C',
    design: { name: 'T2 Lynvik Personell – én side', description: 'Volumbemanning: kort profil på én side. ' + NOTE, ink: '#1B2422', rule: '#C8CDD0', size: 10, name_size: 21, heading_size: 10.5, gap: 0.82, heading_style: 'band', heading_fill: '#E4EEEB', category: 'kompakt' },
    contact: contact('Jonas Aamot', 'Rekrutteringskonsulent', '+47 400 00 202', '', ''),
    label: '', lock: { fonts: false, colours: true, layout: true },
    section_order: ['profile', 'tilgjengelighet', 'certifications', 'experience', 'languages'],
    default_sections: [{ id: 'tilgjengelighet', title: 'Tilgjengelighet' }],
  },
  {
    file: 't3-brattli', name: 'Brattli Helse AS', logo_place: 'top-left', accent: '#5B3A6E',
    design: { name: 'T3 Brattli Helse – helsepersonell', description: 'Helsebemanning: autorisasjon og avdelinger først. ' + NOTE, ink: '#221A28', rule: '#D8C3A0', head_font: 'Georgia', heading_upper: false, heading_size: 12, category: 'akademisk' },
    contact: contact('Siri Haugen', 'Fagansvarlig sykepleie', '+47 400 00 303', 'siri.haugen@brattli.example', ''),
    label: 'Helsepersonell – presentert av', lock: { fonts: true, colours: true, layout: true },
    section_order: ['autorisasjon', 'avdelinger', 'experience', 'education', 'languages', 'certifications', 'referanser'],
    default_sections: [{ id: 'autorisasjon', title: 'Autorisasjon og spesialisering' }, { id: 'avdelinger', title: 'Avdelinger og fagfelt' }, { id: 'referanser', title: 'Referanser' }],
  },
  {
    file: 't4-skarvnes', name: 'Skarvnes Consulting AS', logo_place: 'top-right', accent: '#22577A',
    design: { name: 'T4 Skarvnes Consulting – consultant CV (English)', description: 'IT consultancy: key competencies and selected assignments. ' + 'Made-up test set for CVBuilder: a pattern, not any agency\'s template. Every name, person, colour and logo is invented.', ink: '#17222B', rule: '#80B918', heading_style: 'bar', category: 'teknisk' },
    contact: contact('Henrik Strand', 'Account manager', '+47 400 00 404', 'henrik.strand@skarvnes.example', 'skarvnes.example'),
    label: 'Account manager', lock: { fonts: true, colours: true, layout: true },
    section_order: ['profile', 'skills', 'assignments', 'experience', 'education', 'certifications', 'languages'],
    default_sections: [{ id: 'assignments', title: 'Selected assignments' }],
  },
  {
    file: 't5-vardholm', name: 'Vardholm Rekruttering AS', logo_place: 'above-name', accent: '#B5651D',
    design: { name: 'T5 Vardholm Rekruttering – kortliste', description: 'Rekruttering: kortliste med motivasjon, lønn og oppsigelsestid først. ' + NOTE, ink: '#262626', rule: '#B5651D', header_align: 'center', head_font: 'Garamond', body_font: 'Garamond', size: 11, heading_style: 'double', category: 'formell' },
    contact: contact('Ingeborg Viken', 'Partner', '+47 400 00 505', 'ingeborg.viken@vardholm.example', ''),
    label: 'Kortliste – presentert av', lock: { fonts: false, colours: false, layout: false },
    section_order: ['sammendrag', 'skills', 'experience', 'education'],
    default_sections: [{ id: 'sammendrag', title: 'Sammendrag for kortlisten' }],
  },
];

// ---------- ten made-up candidates ----------

let seq = 0;
const id = (p) => `${p}_${++seq}`;
const job = (company, title, location, start, end, bullets) => ({ id: id('job'), company, title, location, start, end, bullets, bullet_ids: [], evidence: '', confirmed: true });
const edu = (qualification, institution, start, end) => ({ id: id('edu'), qualification, institution, start, end });
const skill = (name, group = '') => ({ id: id('skill'), group, name, evidence: '', confirmed: true });
const lang = (name, level) => ({ id: id('lang'), name, level });
const cert = (name, issuer, year) => ({ id: id('cert'), name, issuer, year });
const section = (sid, title, items) => ({ id: sid, title, items: items.map(([t, sub, date, bullets]) => ({ id: id('item'), title: t, subtitle: sub || '', date: date || '', bullets: bullets || [], bullet_ids: [] })) });

function project(o) {
  seq = 0;
  return {
    version: 3,
    language: o.language || 'no',
    candidate: { name: o.name, email: o.email, phone: o.phone, city: o.city, headline: o.headline, linkedin: '', summary: o.summary, photo: '' },
    target: { role: o.role || '', company: '', url: '', description: '', keywords: [] },
    experience: o.jobs.map((j) => job(...j)),
    education: o.edu.map((e) => edu(...e)),
    skills: o.skills.map((s) => skill(s)),
    languages: o.langs.map((l) => lang(...l)),
    certifications: (o.certs || []).map((c) => cert(...c)),
    interests: [],
    custom_sections: o.sections || [],
    public_context: [],
    options: { layout: o.layout, photo: false, include_interests: false, interest_ids: [], page_limit: 2, ...(o.headings ? { headings: o.headings } : {}) },
    approvals: { facts_confirmed: true },
  };
}

const CANDIDATES = [
  ['01-lagermedarbeider', project({
    layout: 't2-lynvik', name: 'Tobias Eikrem', email: 'tobias.eikrem@example.no', phone: '+47 400 11 001', city: 'Drammen', headline: 'Lagermedarbeider | Truckfører T1–T4',
    summary: 'Lagermedarbeider med seks års erfaring fra plukk, varemottak og truckkjøring i store lagre. Stabil, punktlig og vant med skift.',
    jobs: [['Nordlager Logistikk AS (fiktiv)', 'Lagermedarbeider', 'Drammen', '2021-02', null, ['Plukker 1 100 ordrelinjer i uka med 99,8 % treffsikkerhet.', 'Kjører motvektstruck og skyvemaster i høylager opptil 11 meter.']], ['Fjordfrakt AS (fiktiv)', 'Varemottaker', 'Lier', '2018-06', '2021-01', ['Tok imot og kontrollerte 30 bilar i uka.', 'Registrerte avvik i WMS og fulgte dem opp med leverandør.']]],
    edu: [['Vg2 Transport og logistikk', 'Eksempel videregående skole', '2016', '2018']],
    skills: ['Truck T1–T4', 'Plukk med håndterminal', 'Varemottak', 'WMS', 'HMS'], langs: [['Norsk', 'morsmål'], ['Engelsk', 'godt']],
    certs: [['Truckførerbevis T1–T4', 'Eksempel opplæringssenter', '2018'], ['Førerkort klasse B og C1', 'Statens vegvesen', '2017']],
    sections: [section('tilgjengelighet', 'Tilgjengelighet', [['Kan starte om to uker', '', '', ['Dag- og kveldsskift, også helg.']]])],
  })],
  ['02-kontorgeneralist', project({
    layout: 't1-kvartsfjell', name: 'Hanne Bergsvik', email: 'hanne.bergsvik@example.no', phone: '+47 400 11 002', city: 'Bergen', headline: 'Kontormedarbeider | Fakturering | Kundeservice',
    summary: 'Allsidig kontormedarbeider med erfaring fra fakturering, sentralbord og kundeservice. Rask i Visma og Excel, liker orden og folk.',
    jobs: [['Havbris Eiendom AS (fiktiv)', 'Kontormedarbeider', 'Bergen', '2020-08', null, ['Fakturerer 400 leietakere i måneden i Visma Business.', 'Svarer på 60 henvendelser om dagen på telefon og e-post.']], ['Bryggen Regnskap AS (fiktiv)', 'Resepsjonist', 'Bergen', '2017-01', '2020-07', ['Tok imot besøkende og styrte møteromsbooking for 45 ansatte.']]],
    edu: [['Fagbrev i kontor- og administrasjonsfaget', 'Eksempel fagskole', '2015', '2017']],
    skills: ['Visma Business', 'Excel', 'Fakturering', 'Kundeservice', 'Arkiv'], langs: [['Norsk', 'morsmål'], ['Engelsk', 'flytende']],
    sections: [section('vurdering', 'Konsulentens vurdering', [['', '', '', ['Strukturert og serviceinnstilt; gode referanser fra begge arbeidsgivere.']]]), section('referanser', 'Referanser', [['Oppgis på forespørsel', '', '', []]])],
  })],
  ['03-sykepleier', project({
    layout: 't3-brattli', name: 'Ingvild Sæther', email: 'ingvild.saether@example.no', phone: '+47 400 11 003', city: 'Trondheim', headline: 'Sykepleier | Medisinsk sengepost | Akuttmottak',
    summary: 'Sykepleier med åtte års erfaring fra medisinsk sengepost og akuttmottak. Trygg i akutte situasjoner og vant med vikariater.',
    jobs: [['Eksempel sykehus HF (fiktiv)', 'Sykepleier, akuttmottak', 'Trondheim', '2019-09', null, ['Triagerer 25–40 pasienter per vakt etter RETTS.', 'Veileder nyansatte og studenter.']], ['Eksempel kommune (fiktiv)', 'Sykepleier, sykehjem', 'Malvik', '2016-01', '2019-08', ['Hadde ansvar for legemiddelhåndtering for 22 beboere.']]],
    edu: [['Bachelor i sykepleie', 'Eksempel universitet', '2012', '2015']],
    skills: ['Akuttsykepleie', 'RETTS-triage', 'Legemiddelhåndtering', 'DIPS'], langs: [['Norsk', 'morsmål (C2)'], ['Engelsk', 'C1']],
    certs: [['HLR for helsepersonell', 'Eksempel kursleverandør', '2025']],
    sections: [section('autorisasjon', 'Autorisasjon og spesialisering', [['Autorisert sykepleier', 'Helsedirektoratet', '2015', []]]), section('avdelinger', 'Avdelinger og fagfelt', [['Akuttmottak', '', '6 år', []], ['Medisinsk sengepost', '', '2 år', []]]), section('referanser', 'Referanser', [['Avdelingsleder, akuttmottak', 'Eksempel sykehus HF', '', []], ['Enhetsleder', 'Eksempel kommune', '', []]])],
  })],
  ['04-dotnet-konsulent', project({
    layout: 't4-skarvnes', language: 'en', name: 'Daniel Okafor', email: 'daniel.okafor@example.com', phone: '+47 400 11 004', city: 'Oslo', headline: 'Senior .NET developer | Azure | Integration',
    summary: 'Senior .NET developer with eleven years in public-sector and energy projects. Builds clean integrations on Azure and leads small teams.',
    jobs: [['Example Tech AS (made up)', 'Senior developer', 'Oslo', '2019-03', null, ['Led a team of five that moved 40 integrations to Azure Functions.', 'Cut nightly batch time from 6 hours to 40 minutes.']], ['Example Energy ASA (made up)', 'Developer', 'Stavanger', '2014-08', '2019-02', ['Built the meter-data API used by 300 000 customers.']]],
    edu: [['MSc in Computer Science', 'Example University', '2012', '2014']],
    skills: ['C#', '.NET 8', 'Azure Functions', 'Service Bus', 'SQL Server', 'Terraform'], langs: [['English', 'fluent'], ['Norwegian', 'professional']],
    certs: [['Azure Developer Associate', 'Microsoft', '2023']],
    sections: [section('assignments', 'Selected assignments', [['Public agency (made up)', 'Lead developer', '2023–2025', ['Case-handling integrations, .NET 8, Azure, 12 000 cases a month.']]])],
  })],
  ['05-salgssjef', project({
    layout: 't5-vardholm', name: 'Kristin Holmøy', email: 'kristin.holmoy@example.no', phone: '+47 400 11 005', city: 'Stavanger', headline: 'Salgssjef | B2B | Industri',
    summary: 'Salgssjef med femten års erfaring fra B2B-salg til industri og offshore. Har bygd opp to salgsteam fra grunnen.',
    jobs: [['Eksempel Industri AS (fiktiv)', 'Salgssjef', 'Stavanger', '2018-01', null, ['Leder 9 selgere med samlet budsjett på 240 MNOK.', 'Økte ordreinngangen med 35 % på tre år.']], ['Eksempel Offshore AS (fiktiv)', 'Key account manager', 'Sandnes', '2011-04', '2017-12', ['Ansvar for de 12 største kundene.']]],
    edu: [['Master i økonomi og ledelse', 'Eksempel handelshøyskole', '2006', '2011']],
    skills: ['B2B-salg', 'Salgsledelse', 'Forhandling', 'CRM', 'Budsjett'], langs: [['Norsk', 'morsmål'], ['Engelsk', 'flytende']],
    sections: [section('sammendrag', 'Sammendrag for kortlisten', [['Motivasjon', '', '', ['Vil bygge opp salg mot fornybar industri.']], ['Lønnsforventning og oppsigelsestid', '', '', ['Etter avtale; tre måneders oppsigelse.']]])],
  })],
  ['06-butikkleder', project({
    layout: 't1-kvartsfjell', name: 'Even Nakken', email: 'even.nakken@example.no', phone: '+47 400 11 006', city: 'Hamar', headline: 'Butikkleder | Varehandel',
    summary: 'Butikkleder med ti års erfaring fra dagligvare og byggevare. Gode resultater på svinn, bemanning og kundetilfredshet.',
    jobs: [['Eksempel Dagligvare AS (fiktiv)', 'Butikkleder', 'Hamar', '2019-05', null, ['Leder 22 ansatte og en omsetning på 85 MNOK.', 'Halverte svinnet på to år.']], ['Eksempel Byggevare AS (fiktiv)', 'Avdelingsleder', 'Gjøvik', '2015-02', '2019-04', ['Ansvar for innkjøp og vareplassering i to avdelinger.']]],
    edu: [['Fagbrev i salgsfaget', 'Eksempel videregående skole', '2011', '2013']],
    skills: ['Personalledelse', 'Vaktplaner', 'Svinnkontroll', 'Budsjett'], langs: [['Norsk', 'morsmål'], ['Engelsk', 'godt']],
  })],
  ['07-helsefagarbeider-arabisk', project({
    layout: 't3-brattli', language: 'en', name: 'ليلى حداد', email: 'layla.haddad@example.com', phone: '+47 400 11 007', city: 'Oslo', headline: 'مساعدة تمريض | رعاية المسنين',
    summary: 'مساعدة تمريض بخبرة سبع سنوات في رعاية المسنين والرعاية المنزلية. هادئة وصبورة وتتواصل جيداً مع المرضى وأسرهم.',
    jobs: [['دار رعاية مثال (وهمية)', 'مساعدة تمريض', 'أوسلو', '2020-03', null, ['أقدم الرعاية اليومية لاثني عشر مقيماً.', 'أوثق الملاحظات في النظام الإلكتروني.']], ['خدمة منزلية مثال (وهمية)', 'عاملة رعاية منزلية', 'أوسلو', '2017-09', '2020-02', ['زرت ثمانية مرضى يومياً في منازلهم.']]],
    edu: [['شهادة مساعد تمريض', 'مدرسة مثال المهنية', '2015', '2017']],
    skills: ['رعاية المسنين', 'الإسعافات الأولية', 'التوثيق'], langs: [['العربية', 'اللغة الأم'], ['النرويجية', 'B2']],
    headings: { language: 'العربية', profile: 'الملف الشخصي', skills: 'المهارات الأساسية', experience: 'الخبرة المهنية', education: 'التعليم', certifications: 'الدورات والشهادات', languages: 'اللغات', interests: 'الاهتمامات', contact: 'معلومات الاتصال', present: 'حتى الآن' },
  })],
  ['08-prosjektleder-lang-karriere', project({
    layout: 't1-kvartsfjell', name: 'Arne Kvalheim', email: 'arne.kvalheim@example.no', phone: '+47 400 11 008', city: 'Kristiansand', headline: 'Prosjektleder | Bygg og anlegg | 30 års erfaring',
    summary: 'Prosjektleder med tretti års erfaring fra bygg og anlegg, fra tømrer til prosjektdirektør. Har levert skoler, sykehus og veiprosjekter i tid og kost.',
    jobs: [
      ['Eksempel Entreprenør AS (fiktiv)', 'Prosjektdirektør', 'Kristiansand', '2019-01', null, ['Leder fire prosjektledere med en samlet portefølje på 1,2 mrd. kr.']],
      ['Eksempel Bygg AS (fiktiv)', 'Prosjektleder', 'Kristiansand', '2014-03', '2018-12', ['Leverte en ny ungdomsskole på 9 000 m² til avtalt tid.']],
      ['Eksempel Anlegg AS (fiktiv)', 'Prosjektleder', 'Arendal', '2010-05', '2014-02', ['Ledet 12 km fylkesvei med to bruer.']],
      ['Eksempel Sykehusbygg (fiktiv)', 'Byggeleder', 'Kristiansand', '2006-01', '2010-04', ['Fulgte opp 30 underentreprenører på et sykehusbygg.']],
      ['Eksempel Boligbygg AS (fiktiv)', 'Anleggsleder', 'Grimstad', '2001-08', '2005-12', ['Hadde ansvar for HMS og fremdrift på 140 boliger.']],
      ['Eksempel Tre AS (fiktiv)', 'Formann', 'Lillesand', '1998-02', '2001-07', ['Ledet et lag på åtte tømrere.']],
      ['Eksempel Snekkeri (fiktiv)', 'Tømrer', 'Lillesand', '1994-08', '1998-01', ['Bygde eneboliger og hytter fra grunnmur til tak.']],
      ['Eksempel Byggevare (fiktiv)', 'Lærling', 'Lillesand', '1992-08', '1994-07', ['Fagbrev som tømrer i 1994.']],
    ],
    edu: [['Teknisk fagskole, byggfag', 'Eksempel fagskole', '1999', '2001'], ['Fagbrev i tømrerfaget', 'Eksempel videregående skole', '1990', '1994']],
    skills: ['Prosjektledelse', 'Kontrakter (NS 8405/8407)', 'HMS', 'Fremdrift', 'Kalkyle', 'BIM'], langs: [['Norsk', 'morsmål'], ['Engelsk', 'godt'], ['Tysk', 'grunnleggende']],
    certs: [['Prosjektledelse, videreutdanning', 'Eksempel høgskole', '2008']],
  })],
  ['09-backend-utvikler', project({
    layout: 't4-skarvnes', language: 'en', name: 'Nora Lindqvist', email: 'nora.lindqvist@example.com', phone: '+47 400 11 009', city: 'Bergen', headline: 'Backend developer | .NET | PostgreSQL',
    summary: 'Backend developer with four years in fintech. Writes tested, observable services and enjoys hard data problems.',
    jobs: [['Example Pay AS (made up)', 'Backend developer', 'Bergen', '2022-01', null, ['Built the payout service that handles 2 million transfers a month.', 'Raised test coverage from 40 % to 85 %.']], ['Example Bank (made up)', 'Graduate developer', 'Bergen', '2021-01', '2021-12', ['Rotated through payments, fraud and data teams.']]],
    edu: [['BSc in Informatics', 'Example University', '2017', '2020']],
    skills: ['C#', 'ASP.NET Core', 'PostgreSQL', 'Kafka', 'OpenTelemetry'], langs: [['Swedish', 'native'], ['English', 'fluent'], ['Norwegian', 'fluent']],
  })],
  ['10-regnskapsforer', project({
    layout: 't5-vardholm', name: 'Sondre Myrvang', email: 'sondre.myrvang@example.no', phone: '+47 400 11 010', city: 'Tromsø', headline: 'Autorisert regnskapsfører | Controller',
    summary: 'Autorisert regnskapsfører med ni års erfaring fra byrå og industri. Ryddig, presis og god til å forklare tall for ledere.',
    jobs: [['Eksempel Regnskap AS (fiktiv)', 'Autorisert regnskapsfører', 'Tromsø', '2018-09', null, ['Fører regnskap for 35 små og mellomstore bedrifter.', 'Innførte elektronisk fakturaflyt hos 20 kunder.']], ['Eksempel Fisk AS (fiktiv)', 'Controller', 'Tromsø', '2015-01', '2018-08', ['Laget månedlig rapportering til ledelse og styre.']]],
    edu: [['Bachelor i regnskap og revisjon', 'Eksempel universitet', '2011', '2014']],
    skills: ['Årsoppgjør', 'Visma', 'Tripletex', 'Rapportering', 'MVA'], langs: [['Norsk', 'morsmål'], ['Engelsk', 'godt']],
    sections: [section('sammendrag', 'Sammendrag for kortlisten', [['Motivasjon', '', '', ['Ønsker en controllerrolle nærmere driften.']], ['Oppsigelsestid', '', '', ['To måneder.']]])],
  })],
];

// ---------- write ----------

function write(rel, data) {
  const file = path.join(ROOT, rel);
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, data);
}

for (const s of STYLES) {
  const image = logo(s.name.replace(/ AS$/, ''), s.accent);
  write(`logos/${s.file}.png`, image);
  const design = {
    ...base,
    accent: s.accent,
    ...s.design,
    id: s.file,
    agency: { name: s.name, logo: image.toString('base64'), logo_place: s.logo_place, contact: s.contact, label: s.label, lock: s.lock },
    section_order: s.section_order,
    default_sections: s.default_sections,
  };
  write(`designs/${s.file}.cvdesign.json`, JSON.stringify(design, null, 1) + '\n');
}
for (const [file, p] of CANDIDATES) write(`candidates/${file}.json`, JSON.stringify(p, null, 1) + '\n');
console.log(`${STYLES.length} designs and ${CANDIDATES.length} candidates written to ${ROOT}`);
