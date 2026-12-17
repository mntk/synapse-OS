#!/usr/bin/env python3
"""Render Synapse OS's editable SVG documentation from deterministic source.

Usage: python3 scripts/render_diagrams.py
No dependencies beyond the Python standard library. Run from any directory.
The diagrams describe proposed architecture, not implemented services.
"""
from pathlib import Path
from html import escape
from math import cos, sin, pi
ROOT=Path(__file__).resolve().parents[1]
OUT=ROOT/'assets'/'diagrams'
BRAND=ROOT/'assets'/'branding'
OUT.mkdir(parents=True,exist_ok=True)
BRAND.mkdir(parents=True,exist_ok=True)
C={'bg':'#0B1120','panel':'#151E2E','raised':'#192638','border':'#334155','fg':'#F1F5F9','muted':'#B1C0D4','dim':'#8193AB','blue':'#38BDF8','indigo':'#A5B4FC','green':'#34D399','pink':'#F472B6','amber':'#FBBF24'}
F='Inter, Segoe UI, DejaVu Sans, sans-serif'
MONO='JetBrains Mono, Consolas, DejaVu Sans Mono, monospace'
class Board:
 def __init__(self,w,h,title,desc='',footer='PROPOSED ARCHITECTURE · DESIGN PHASE',hero=False):
  self.w,self.h=w,h; self.a=[]
  self.a.append(f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" role="img"><title>{escape(title)}</title><desc>{escape(desc)}</desc><defs><pattern id="grid" width="32" height="32" patternUnits="userSpaceOnUse"><path d="M32 0H0V32" fill="none" stroke="#64748b" stroke-opacity=".10"/></pattern><linearGradient id="bg" x1="0" x2="1" y1="0" y2="1"><stop stop-color="#0B1120"/><stop offset="1" stop-color="#111E33"/></linearGradient>')
  for key in ['blue','indigo','green','pink','amber','dim']:
   self.a.append(f'<marker id="arrow-{key}" markerWidth="10" markerHeight="10" refX="8" refY="5" orient="auto" markerUnits="userSpaceOnUse"><path d="M0 0 L10 5 L0 10 Z" fill="{C[key]}"/></marker>')
  self.a.append('</defs>')
  self.a.append(f'<rect width="{w}" height="{h}" rx="16" fill="url(#bg)"/><rect width="{w}" height="{h}" rx="16" fill="url(#grid)"/><rect x="1" y="1" width="{w-2}" height="{h-2}" rx="15" fill="none" stroke="{C["border"]}"/>')
  if not hero:
   self.text(42,43,'SYNAPSE OS',16,'blue',700,mono=True)
   self.text(42,82,title,32,'fg',740)
   self.text(42,108,desc,17,'muted')
   self.line(42,125,w-42,125,'border',1)
   self.line(42,h-45,w-42,h-45,'border',1)
   self.text(42,h-19,footer,13,'dim',600,mono=True)
   self.text(w-42,h-19,'RUST-FIRST / V0.3',13,'dim',600,anchor='end',mono=True)
 def color(self,k): return C.get(k,k)
 def text(self,x,y,s,size=18,color='fg',weight=400,anchor='start',mono=False):
  self.a.append(f'<text x="{x}" y="{y}" text-anchor="{anchor}" font-family="{MONO if mono else F}" font-size="{size}" font-weight="{weight}" fill="{self.color(color)}">{escape(str(s))}</text>')
 def rect(self,x,y,w,h,fill='panel',stroke='border',r=12,sw=1.4,dash=False):
  self.a.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" fill="{self.color(fill)}" stroke="{self.color(stroke)}" stroke-width="{sw}"'+(' stroke-dasharray="7 6"' if dash else '')+'/>')
 def line(self,x,y,x2,y2,c='blue',sw=2):
  self.a.append(f'<path d="M{x} {y}L{x2} {y2}" fill="none" stroke="{self.color(c)}" stroke-width="{sw}"/>')
 def wire(self,pts,c='blue',arrow=True,dash=False,sw=2):
  self.a.append('<polyline points="'+ ' '.join(f'{x},{y}' for x,y in pts)+'" fill="none" stroke="'+self.color(c)+'" stroke-width="'+str(sw)+'" stroke-linejoin="round" stroke-linecap="round"'+(f' marker-end="url(#arrow-{c})"' if arrow else '')+(' stroke-dasharray="7 5"' if dash else '')+'/>')
 def zone(self,x,y,w,h,title,c):
  self.rect(x,y,w,h,'#101929',c,16,1.3,True)
  self.rect(x+14,y+13,len(title)*8.6+25,27,'raised',c,6,1)
  self.text(x+25,y+32,title,14,c,700,mono=True)
 def label(self,x,y,s,c='muted',size=14,anchor='middle'):
  self.text(x,y,s,size,c,650,anchor)
 def card(self,x,y,w,h,title,lines=(),c='blue',sub=None,ts=22,ls=16):
  self.rect(x,y,w,h,'panel',c,10,1.3)
  self.rect(x,y,5,h,c,c,2,0)
  self.text(x+18,y+32,title,ts,'fg',650)
  off=58
  if sub:
   self.text(x+18,y+55,sub,14,c,550); off=79
  for i,s in enumerate(lines):
   self.text(x+18,y+off+i*(ls+8),s,ls,'muted')
 def strip(self,x,y,w,h,title,s,c='green'):
  self.rect(x,y,w,h,'#132333',c,10,1.3)
  self.text(x+18,y+29,title,19,c,700)
  self.text(x+18,y+52,s,15,'fg')
 def mark(self,cx,cy,r):
  # Eight spokes and ring echo the original Synapse logo.
  pts=[(cx+r*cos(-pi/2+i*pi/4),cy+r*sin(-pi/2+i*pi/4)) for i in range(8)]
  self.a.append('<polygon points="'+ ' '.join(f'{x:.2f},{y:.2f}' for x,y in pts)+'" stroke="#6EA8D3" stroke-width="3.5" fill="none" opacity=".9"/>')
  for x,y in pts:
   dx=x-cx;dy=y-cy
   self.line(cx+dx*.33,cy+dy*.33,x,y,'#6EA8D3',3.5)
   self.a.append(f'<circle cx="{x}" cy="{y}" r="{r*.105}" fill="#C5EBFD"/>')
  self.a.append(f'<circle cx="{cx}" cy="{cy}" r="{r*.36}" fill="#10263A" stroke="#6EA8D3" stroke-width="3.5"/><circle cx="{cx}" cy="{cy}" r="{r*.15}" fill="#C5EBFD"/>')
 def save(self,p):
  p.write_text('\n'.join(self.a+['</svg>'])+'\n',encoding='utf-8')

def hero():
 b=Board(1200,316,'Synapse OS — Personal intelligence infrastructure','Local-first, model-agnostic control plane for AI, knowledge and workflows.',hero=True)
 b.rect(46,45,115,115,'#102639','#32526C',25)
 b.mark(103,102,39)
 b.text(185,88,'SYNAPSE',50,'fg',750);b.text(443,88,'OS',50,'blue',750)
 b.text(186,119,'PERSONAL INTELLIGENCE INFRASTRUCTURE',15,'blue',650,mono=True)
 b.text(46,200,'Your intelligence. Your infrastructure.',30,'fg',600)
 b.text(46,239,'Your data. Your decisions.',30,'fg',600)
 b.text(46,281,'LOCAL-FIRST  /  MODEL-AGNOSTIC  /  RUST-FIRST',16,'muted',650,mono=True)
 # restrained network graphic and the architectural principle, not arbitrary ornament
 b.mark(988,145,86)
 for x,y,s in [(855,38,'KNOWLEDGE'),(1120,38,'AGENTS'),(855,264,'WORKSPACES'),(1120,264,'MODELS')]:
  b.text(x,y,s,13,'muted',600,anchor='middle',mono=True)
 b.line(904,94,849,51,'border',1.8);b.line(1072,94,1127,51,'border',1.8)
 b.line(904,195,849,250,'border',1.8);b.line(1072,195,1127,250,'border',1.8)
 b.save(BRAND/'hero-banner.svg')
 b=Board(256,256,'Synapse OS icon','Eight connected nodes and a central hub.',hero=True);b.rect(15,15,226,226,'#102639','#32526C',42);b.mark(128,128,82);b.save(BRAND/'logo.svg')

def overview():
 b=Board(1200,815,'A personal intelligence environment','One control plane, multiple interfaces, bounded capabilities and specialized workspaces.')
 b.zone(42,147,1116,91,'ACCESS & INTAKE','blue')
 for i,(t,s) in enumerate([('Desktop / web','Tauri · React'),('Mobile / terminal','PWA · CLI · TUI'),('IDE / folders','Paired connector'),('Command / inbox','Capture & search')]):
  x=65+i*274;b.text(x,204,t,19,'fg',650);b.text(x,224,s,14,'muted')
 b.wire([(600,238),(600,266)],'blue')
 b.rect(232,266,736,112,'#152C43','blue',15,1.7)
 b.mark(291,322,37)
 b.text(350,306,'SYNAPSE CORE',26,'fg',700)
 b.text(350,336,'Rust · typed task state · policy · event API',17,'blue',600)
 b.text(350,360,'One authoritative context for people, agents and tools',16,'muted')
 for cx in (224,600,976):
  b.wire([(600,378),(600,397),(cx,397),(cx,421)],'indigo')
 b.card(42,421,364,124,'Tasks & execution',['Personal agenda · agent runs','Bounded loop · human review'],'indigo',ts=21,ls=16)
 b.card(418,421,364,124,'Knowledge & memory',['Evidence · search · provenance','Topic monitoring · signal inbox'],'green',ts=21,ls=16)
 b.card(794,421,364,124,'Models & integrations',['Provider routes · cost caps','Approved MCP / app capabilities'],'amber',ts=21,ls=16)
 for cx in (224,600,976):
  b.wire([(cx,545),(cx,565),(600,565),(600,584)],'dim',arrow=False,sw=1.6)
 b.wire([(600,565),(600,590)],'blue')
 b.rect(42,590,1116,87,'panel','border',11)
 b.text(61,620,'SPECIALIZED WORKSPACES',15,'blue',650,mono=True)
 labels=['Engineering','Academic','Music & audio','Business','Creative','Learning','Personal']
 for i,l in enumerate(labels):
  x=62+i*155;b.rect(x,635,147,29,'#1C3044','border',5,1);b.text(x+73.5,655,l,13,'fg',600,'middle')
 b.strip(42,693,1116,65,'Security and transparency across every layer','Explicit scope  ·  local/cloud privacy  ·  budget reservation  ·  approval-bound artifacts  ·  activity ledger','pink')
 b.save(OUT/'system-overview.svg')

def engineering():
 b=Board(1600,1180,'Engineering blueprint','Rust-first control plane · local SQLite first · optional private cloud workers · external providers only by grant.')
 b.zone(42,145,298,875,'OWNER / DEVICES','blue')
 b.zone(362,145,835,455,'CONTROL PLANE / STATE','indigo')
 b.zone(362,623,835,397,'EXECUTION / GATEWAY','green')
 b.zone(1219,145,339,875,'REVIEW / DELIVERY','pink')
 b.card(58,198,266,149,'Owner interfaces',['Desktop / web / mobile','CLI / TUI / IDE','Shared task & review API'],'blue',sub='Tauri · React · Clap',ts=20,ls=16)
 b.card(58,376,266,177,'Paired connector',['Explicit roots & pairing','Stage manifest + hash','Deny unapproved upload','Original files untouched'],'blue',sub='Rust daemon · Notify',ts=20,ls=16)
 b.card(58,584,266,191,'Privacy policy',['Local-only: no upload','Private server or hybrid','External context preview','Revocable device grants'],'pink',sub='Scope before all I/O',ts=20,ls=16)
 b.card(58,806,266,177,'User owns decisions',['Accept / reject outcome','Pause / cancel / revoke','Review cost & context','Export approved records'],'pink',sub='Human decision boundary',ts=20,ls=16)
 # client to API pipes, clear corridors between zones
 b.wire([(324,262),(351,262),(351,257),(378,257)],'blue')
 b.wire([(324,467),(349,467),(349,289),(378,289)],'blue')
 b.card(378,198,394,154,'Authenticated control API',['Preflight digest · immutable task spec','JSON REST · event cursor / SSE','Object-level access checks'],'indigo',sub='Rust · Tokio · Axum/Tower',ts=22,ls=16)
 b.card(787,198,394,154,'Policy & budget service',['Scope + model route + limits','Reserve before paid calls','Cancel / reconcile unknown charges'],'amber',sub='Deterministic policy outside the model',ts=22,ls=16)
 b.wire([(772,265),(787,265)],'amber')
 # persistence connectors (join from API)
 b.wire([(575,352),(575,375),(505,375),(505,392)],'indigo')
 b.wire([(575,375),(780,375),(780,392)],'indigo')
 b.wire([(575,375),(1053,375),(1053,392)],'indigo')
 b.card(378,392,253,176,'Authoritative state',['SQLite local first','PostgreSQL remote','Task / memory / audit','Transactions + ACLs'],'indigo',sub='SQLx · migrations',ts=19,ls=15)
 b.card(652,392,253,176,'Artifact store',['Private snapshots','Content hashes','Versioned deliverables','Retention / export'],'blue',sub='Opaque references',ts=19,ls=15)
 b.card(926,392,255,176,'Durable jobs',['Transactional outbox','Lease + fencing token','Dedupe / retry limits','No double delivery'],'indigo',sub='Database-backed queue',ts=19,ls=15)
 b.wire([(1053,568),(1053,610),(700,610),(700,675)],'green')
 b.card(378,675,394,139,'Trusted supervisor',['Validate lease, scope, caps & snapshot','Evidence / checkpoints → API','Revoke side effects on pause/cancel'],'green',sub='Rust state machine',ts=21,ls=15)
 b.card(787,675,394,139,'Trusted tool / model gateway',['Scoped calls · approved destinations','Provider key stays outside sandbox','Audit actual route and context manifest'],'amber',sub='Typed ports · MCP · model adapters',ts=21,ls=15)
 b.wire([(772,748),(787,748)],'amber')
 b.wire([(575,814),(575,839)],'green')
 b.wire([(984,814),(984,824)],'amber',arrow=False)
 b.card(378,839,394,149,'Isolated task sandbox',['Disposable workspace, non-privileged','Allowed tools & resource boundaries','No host socket or owner credentials','Test / produce candidate artifact'],'green',ts=21,ls=15)
 b.card(787,839,190,149,'Local / private',['Mock · Ollama','Local-only route','No external API'],'green',ts=18,ls=15)
 b.card(991,839,190,149,'External API',['BYOK, opt-in','Approved data only','Budget + policy'],'amber',ts=18,ls=15)
 # Gateway bifurcates to both providers.
 b.wire([(984,824),(882,824),(882,839)],'green')
 b.wire([(984,824),(1086,824),(1086,839)],'amber')
 # Review zone
 b.card(1235,198,307,179,'Task state machine',['Draft → preflight → queued','Running → verifying','Awaiting review → complete','Pause / block / fail / cancel'],'pink',sub='Server-validated transitions',ts=20,ls=15)
 b.card(1235,408,307,193,'Verification record',['Acceptance evidence','Commands & exit status','Candidate artifact hash','Provider usage and limits','No fabricated metrics'],'green',sub='Observable evidence',ts=20,ls=15)
 b.card(1235,632,307,175,'Human approval',['Exact artifact + base version','Approved action + destination','Owner / expiry / policy digest','Changed result → reapprove'],'pink',sub='No agent self-approval',ts=20,ls=15)
 b.card(1235,838,307,145,'Authorized delivery',['Patch / report / artifact','Explicit integration action','Audit accepted outcome'],'amber',sub='No automatic merge',ts=20,ls=15)
 b.wire([(1181,275),(1208,275),(1208,286),(1235,286)],'pink')
 b.wire([(1388,377),(1388,408)],'pink')
 b.wire([(1388,601),(1388,632)],'pink')
 b.wire([(1388,807),(1388,838)],'pink')
 b.strip(42,1043,1516,70,'Invariant: one shared task / workspace policy','Knowledge, automations, agent runs and integrations use the same permission, budget, state and review boundaries.','pink')
 b.save(OUT/'engineering-blueprint.svg')

def lifecycle():
 b=Board(1200,758,'Agent execution lifecycle','Every attempt is bounded. An evaluated result is not authorization to deliver.')
 # first row, second row flows left
 positions=[(42,163),(325,163),(608,163),(891,163),(891,332),(608,332),(325,332),(42,332)]
 items=[('Draft','Objective + acceptance','blue'),('Preflight','Scope, route, caps, digest','blue'),('Queued','Persist job + lease','indigo'),('Running','Isolated candidate work','green'),('Verifying','Deterministic checks','green'),('Awaiting review','Artifact hash + evidence','pink'),('Approved delivery','Owner authorizes action','pink'),('Completed','Persist accepted outcome','indigo')]
 for (x,y),(t,s,c) in zip(positions,items):b.card(x,y,267,95,t,[s],c,ts=21,ls=16)
 for i in range(3):b.wire([(positions[i][0]+267,210),(positions[i+1][0],210)],'blue')
 b.wire([(1024,258),(1024,332)],'green')
 for i in range(4,7):b.wire([(positions[i][0],379),(positions[i+1][0]+267,379)],'pink' if i in (4,5) else 'indigo')
 # repeat loop between verifying and running around outer right edge
 b.wire([(1125,332),(1161,332),(1161,281),(1125,281),(1125,258)],'amber',dash=True)
 b.text(1037,305,'bounded retry',13,'amber',650)
 b.rect(42,459,1116,146,'#151E2E','amber',12)
 b.text(61,490,'STOP CONDITIONS',19,'amber',650,mono=True)
 for i,(t,s) in enumerate([('Blocked','No remaining budget / no progress'),('Paused','Owner or policy intervention'),('Failed','Unrecoverable error'),('Cancelled','Stop new calls and delivery')]):
  x=62+i*274;b.text(x,532,t,18,'fg',650);b.text(x,557,s,13,'muted')
 b.text(62,584,'Persist evidence, reconcile in-flight work, and revalidate policy before any resume.',15,'muted')
 b.strip(42,626,1116,73,'Personal tasks remain independent','Delegation creates a linked agent run. A finished run does not silently mark the owner’s task complete.','pink')
 b.save(OUT/'agent-lifecycle.svg')

def knowledge():
 b=Board(1200,790,'Knowledge & monitoring architecture','Collect evidence with provenance, surface changes, and turn reviewed signals into useful work.')
 b.zone(42,146,1116,170,'RADAR / CHANGE DETECTION','green')
 for i,(t,l) in enumerate([('Approved sources',['Documents · feeds · URLs']),('Topic monitor',['Query · cadence · scope']),('Change detection',['Hash · dedupe · freshness']),('Signal inbox',['Evidence · timestamp · review'])]):
  x=60+i*275;b.card(x,196,251,93,t,l,'green',ts=19,ls=15)
  if i<3:b.wire([(x+251,242),(x+275,242)],'green')
 b.wire([(1010,316),(1010,339),(932,339),(932,365)],'green')
 b.card(42,365,344,135,'Source & note registry',['Owner-controlled context','Links, citations and annotations','Versioned evidence'],'blue',ts=22,ls=16)
 b.card(406,365,344,135,'Knowledge store',['Personal / project / task memory','Typed relationships and tags','Scope-checked search'],'indigo',ts=22,ls=16)
 b.card(770,365,388,135,'Review and act',['Dismiss or save as note','Create personal task','Prepare scoped agent run'],'pink',ts=22,ls=16)
 b.wire([(386,433),(406,433)],'indigo');b.wire([(750,433),(770,433)],'pink')
 b.wire([(932,500),(932,526),(578,526),(578,548)],'pink')
 b.rect(42,548,1116,104,'panel','border',12)
 b.text(62,579,'RETRIEVAL / FUTURE SEMANTIC SEARCH',16,'indigo',650,mono=True)
 b.text(62,609,'Authorized query → scope filter → lexical search (first) / vector retrieval (later) → cited context',18,'fg',550)
 b.text(62,634,'Separate source facts, generated summaries, inferred relations and reviewed knowledge.',16,'muted')
 b.strip(42,669,1116,63,'Privacy invariant','No cross-workspace retrieval or external prompt context without the matching explicit grant.','pink')
 b.save(OUT/'knowledge-architecture.svg')

def security():
 b=Board(1200,765,'Security & trust boundaries','Default deny, restricted execution, explicit external destinations and evidence-bound approval.')
 b.zone(42,151,350,420,'OWNER DEVICE','blue')
 b.zone(408,151,384,420,'TRUSTED CONTROL PLANE','indigo')
 b.zone(808,151,350,420,'RESTRICTED EXECUTION','green')
 b.card(60,200,314,139,'Staged project snapshot',['Canonical roots + exclusions','Manifest + hash review','No broad folder upload'],'blue',ts=20,ls=15)
 b.card(60,369,314,155,'Retained local context',['Local-only data stays local','OS vault for credentials','Device grant can be revoked'],'pink',ts=20,ls=15)
 b.card(426,200,348,139,'Policy & model gateway',['Scoped lease + owner grant','Classify data destinations','Pre-call reservation + audit'],'indigo',ts=20,ls=15)
 b.card(426,369,348,155,'Approval & artifact store',['Hash + version + destination','Exact owner-authorized effect','Retention and export policy'],'pink',ts=20,ls=15)
 b.card(826,200,314,139,'Isolated task worker',['Writable staged workspace','Tool allowlist + resource caps','No host credentials or socket'],'green',ts=20,ls=15)
 b.card(826,369,314,155,'Optional provider route',['Gateway-mediated requests','External only if approved','No silent provider fallback'],'amber',ts=20,ls=15)
 b.wire([(374,270),(426,270)],'blue')
 b.wire([(774,270),(826,270)],'green')
 b.wire([(982,339),(982,369)],'amber',dash=True)
 b.wire([(826,310),(801,310),(801,347),(600,347),(600,369)],'pink')
 b.strip(42,596,1116,70,'Observable events, not private reasoning','Record actor, scope, destination, attempts, tool results, meter, artifact and approval state with redaction.','indigo')
 b.text(42,699,'External provider retention and training policies must be checked before activation.',16,'muted')
 b.save(OUT/'security-architecture.svg')

def deployment():
 b=Board(1200,760,'Deployment topology','Three initial operating modes. Same core contract, different compute and data boundaries.')
 for x,title,c,sub,boxes,notes in [
  (42,'Local-only','green','Offline-capable owner device',[('Desktop / CLI','Paired local connector'),('Synapse core','SQLite + local artifacts'),('Local model','Mock / approved local inference')],['No external upload or inference','Owner manages device and backups']),
  (418,'Private cloud','blue','Owner-controlled VPS',[('Desktop / mobile','Authenticated private API'),('Synapse core + worker','PostgreSQL + private artifacts'),('Private inference','Owner-approved model host')],['Remote job may outlive laptop','Owner pays VPS / compute']),
  (794,'Hybrid','indigo','Local control + approved remote work',[('Local context','Private retained data'),('Private server + worker','Approved snapshot / queue'),('Allowed provider','Explicit local or external route')],['Only approved context leaves device','BYOK for optional external API'])
 ]:
  b.zone(x,149,364,474,title.upper(),c)
  b.text(x+18,208,sub,16,'muted')
  for i,(t,s) in enumerate(boxes):
   y=232+i*103;b.card(x+18,y,328,84,t,[s],c,ts=20,ls=15)
   if i<2:b.wire([(x+182,y+84),(x+182,y+103)],c)
  b.text(x+18,571,notes[0],14,'fg',550);b.text(x+18,594,notes[1],14,'muted')
 b.strip(42,641,1116,65,'Managed hosting is a future option, not an MVP commitment','Same explicit grants and owner-visible billing; multi-tenant isolation and independent review required.','amber')
 b.save(OUT/'deployment-topology.svg')

def workspaces():
 b=Board(1200,760,'Workspace ecosystem','Specialized context and capabilities, not seven independent engines.')
 cards=[('Engineering','Code, tests and patch review','IDE · Git · terminal','blue'),('Academic','Evidence matrix and citations','Papers · bibliography · PDF','green'),('Music & audio','Arrangement and session review','Ableton · MCP · OSC · MIDI','indigo'),('Business','Market research and qualification','Approved sources · spreadsheets','amber'),('Creative','Design and media review','Asset versions · design tools','pink'),('Learning','Study plans and exercises','Notes · examples · practice','green')]
 for i,(t,d,inte,c) in enumerate(cards):
  x=42+(i%3)*376;y=153+(i//3)*155;b.card(x,y,364,137,t,[d,inte],c,ts=22,ls=16)
 b.card(42,463,1116,89,'Personal & planning',['Goals · agenda · commitments · weekly review · approved calendar integrations'],'blue',ts=22,ls=16)
 for x in (224,600,976):b.wire([(x,552),(x,576),(600,576),(600,594)],'indigo',arrow=False,sw=1.5)
 b.wire([(600,576),(600,597)],'indigo')
 b.rect(42,597,1116,109,'#152C43','blue',12)
 b.text(62,628,'SHARED ENGINE',19,'blue',700,mono=True)
 b.text(62,660,'Projects  ·  human tasks  ·  agent runs  ·  memory  ·  monitors  ·  workflows',22,'fg',600)
 b.text(62,686,'Every workspace has independent context, source grants and delivery policy.',16,'muted')
 b.save(OUT/'workspace-ecosystem.svg')

def interfaces():
 b=Board(1200,716,'Unified interface architecture','Choose the surface appropriate to the task. All clients share contracts, permissions and events.')
 for i,(t,sub,c) in enumerate([('Desktop','Tauri + React','blue'),('Web / mobile','PWA · responsive UI','blue'),('CLI / TUI','Clap · Ratatui','indigo'),('IDE / service','Paired native connector','indigo')]):
  x=42+i*282;b.card(x,157,267,101,t,[sub],c,ts=22,ls=16)
  b.wire([(x+133,258),(x+133,281),(600,281),(600,308)],'blue',arrow=False)
 b.wire([(600,281),(600,308)],'blue')
 b.rect(42,308,1116,92,'#152C43','blue',12)
 b.text(62,342,'Authenticated shared API',24,'fg',650)
 b.text(62,372,'Versioned contracts · SSE event stream · scoped identity · one policy and state model',18,'muted')
 for cx in (224,600,976):b.wire([(600,400),(600,415),(cx,415),(cx,429)],'indigo')
 for i,(t,lines,c) in enumerate([('Workspaces & tasks',['Overview and inbox','Context / projects / agenda'],'blue'),('Knowledge & radar',['Source registry and search','Monitors, signals, research'],'green'),('Agents & system',['Run inspector and review','Models, usage and security'],'pink')]):
  x=42+i*376;b.card(x,429,364,128,t,lines,c,ts=22,ls=16)
 b.strip(42,588,1116,76,'Desktop layout','Persistent navigation  ·  central workspace  ·  collapsible context inspector  ·  command palette','indigo')
 b.save(OUT/'interface-architecture.svg')

if __name__=='__main__':
 for render in [hero,overview,engineering,lifecycle,knowledge,security,deployment,workspaces,interfaces]:render()
 print('Rendered Synapse OS SVG assets.')
