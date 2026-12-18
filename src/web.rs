//! Trilingual web UI: HR diagram board.
pub const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1439 — Star Life Cycle</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:#0a0d1c;color:#f5f1e3}
.wrap{max-width:1180px;margin:auto;padding:22px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
h1{font-size:clamp(28px,5vw,46px);margin:4px 0}.accent{color:#fde68a}
.pills{display:flex;gap:8px;flex-wrap:wrap}
button{border:1px solid #fde68a;background:#1a1d33;color:#f5f1e3;border-radius:999px;padding:9px 16px;cursor:pointer}
button.on{background:#fde68a;color:#241a02;font-weight:700}
.board{display:grid;grid-template-columns:minmax(0,1.7fr) minmax(260px,1fr);gap:18px;margin-top:18px}
@media(max-width:820px){.board{grid-template-columns:1fr}}
.panel{background:rgba(26,29,51,.75);backdrop-filter:blur(14px);border:1px solid #4a4430;border-radius:24px;padding:18px}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(130px,1fr));gap:12px;margin-top:14px}
.stat{background:#12152a;border:1px solid #4a4430;border-radius:18px;padding:14px}
.big{font-size:clamp(24px,4vw,38px);font-weight:800;color:#fde68a;overflow-wrap:anywhere}
.meta{color:#d6cfb4;font-size:14px;line-height:1.6}
input[type=range]{width:100%;accent-color:#fde68a}
ol{line-height:1.9;padding-left:22px}
</style></head><body><div class="wrap">
<header><div><div class="accent">ARA 1439 · 127.0.0.1:14390</div><h1 data-i="title"></h1><div data-i="sub"></div></div>
<nav class="pills" id="langs"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<div class="board">
<section class="panel"><h2 data-i="hr"></h2><div id="chart"></div><p class="meta" data-i="hrnote"></p></section>
<aside class="panel"><label><span data-i="mass"></span>: <b id="massv">1.0</b> M☉</label>
<input id="mass" type="range" min="-1" max="1.78" step="0.01" value="0">
<div class="stats">
<div class="stat"><div class="big" id="spec">G</div><div data-i="spectral"></div></div>
<div class="stat"><div class="big" id="temp">–</div><div data-i="temp"></div></div>
<div class="stat"><div class="big" id="lum">–</div><div data-i="lum"></div></div>
<div class="stat"><div class="big" id="life">–</div><div data-i="life"></div></div>
</div>
<h3 data-i="stages"></h3><ol id="stages"></ol>
<p class="meta"><span data-i="fate"></span>: <b id="fate">–</b></p>
<p class="meta" id="msg"></p></aside>
</div>
<footer class="panel meta" style="margin-top:18px" data-i="note"></footer>
</div><script>
const I18N={
en:{
"title":"Star Life Cycle","sub":"Stellar evolution and the HR diagram, from one slider","hr":"HR diagram board","hrnote":"Main sequence: hot and bright at top-left, cool and dim at bottom-right. The ring is your star.","mass":"Mass","spectral":"spectral class","temp":"temperature (K)","lum":"luminosity (L☉)","life":"main-sequence life (Gyr)","stages":"Life stages","fate":"Final fate","note":"Textbook mass scalings (L∝M³·⁵, t∝M⁻²·⁵) for learning — real stars vary with composition and rotation.","loading":"Loading…","error":"Could not reach the local API."
},
pt:{
"title":"Ciclo de Vida Estelar","sub":"Evolução estelar e o diagrama HR, num controle só","hr":"Quadro do diagrama HR","hrnote":"Sequência principal: quente e brilhante no canto superior esquerdo, fria e fraca no inferior direito. O anel é a sua estrela.","mass":"Massa","spectral":"classe espectral","temp":"temperatura (K)","lum":"luminosidade (L☉)","life":"vida na sequência principal (Ganos)","stages":"Fases da vida","fate":"Destino final","note":"Leis de escala de livro-texto (L∝M³·⁵, t∝M⁻²·⁵) para aprender — estrelas reais variam com composição e rotação.","loading":"Carregando…","error":"Não foi possível falar com a API local."
},
es:{
"title":"Ciclo de Vida Estelar","sub":"Evolución estelar y el diagrama HR, con un solo control","hr":"Tablero del diagrama HR","hrnote":"Secuencia principal: caliente y brillante arriba a la izquierda, fría y tenue abajo a la derecha. El anillo es tu estrella.","mass":"Masa","spectral":"clase espectral","temp":"temperatura (K)","lum":"luminosidad (L☉)","life":"vida en la secuencia principal (Gaños)","stages":"Etapas de la vida","fate":"Destino final","note":"Leyes de escala de libro de texto (L∝M³·⁵, t∝M⁻²·⁵) para aprender: las estrellas reales varían con composición y rotación.","loading":"Cargando…","error":"No se pudo contactar la API local."
}};
let lang=localStorage.getItem("ara1439-lang")||"en"; if(!I18N[lang])lang="en";
let points=[], current=null;
function t(k){return I18N[lang][k]||k}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i]").forEach(e=>e.textContent=t(e.dataset.i));
 document.querySelectorAll("#langs button").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang)); render();}
const px=tt=>70+(Math.log10(45000)-Math.log10(tt))/(Math.log10(45000)-Math.log10(2500))*640;
const py=l=>400-(Math.log10(Math.max(l,1e-4))+4)/10*340;
function render(){
 const line=points.map(p=>px(p.temperature)+","+py(p.luminosity)).join(" ");
 const dots=points.map(p=>`<circle cx="${px(p.temperature)}" cy="${py(p.luminosity)}" r="6" fill="#fde68a"/>`).join("");
 const ring=current?`<circle cx="${px(current.temperature)}" cy="${py(current.luminosity)}" r="15" fill="none" stroke="#fff" stroke-width="3"/>`:"";
 document.getElementById("chart").innerHTML=`<svg viewBox="0 0 760 440" style="width:100%"><rect width="760" height="440" rx="18" fill="#0d1024"/><polyline points="${line}" fill="none" stroke="#fde68a" stroke-width="4"/>${dots}${ring}</svg>`;
 if(current){document.getElementById("spec").textContent=current.spectral;
  document.getElementById("temp").textContent=Math.round(current.temperature).toLocaleString();
  document.getElementById("lum").textContent=current.luminosity<0.01?current.luminosity.toExponential(1):current.luminosity.toFixed(2);
  document.getElementById("life").textContent=current.lifetime_gyr<0.01?current.lifetime_gyr.toExponential(1):current.lifetime_gyr.toFixed(2);
  document.getElementById("fate").textContent=current.fate;
  document.getElementById("stages").innerHTML=current.stages.map(s=>`<li>${s.stage} <span class="meta">×${s.at_fraction}</span></li>`).join("");}}
async function update(){const m=Math.pow(10,+document.getElementById("mass").value);
 document.getElementById("massv").textContent=m.toFixed(2);
 try{const r=await fetch("/api/star",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify({mass:m})});
 current=await r.json(); document.getElementById("msg").textContent=""; render();}
 catch(e){document.getElementById("msg").textContent=t("error")}}
document.querySelectorAll("#langs button").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1439-lang",lang);apply();});
document.getElementById("mass").oninput=update;
fetch("/api/demo").then(r=>r.json()).then(d=>{points=d.hr_points;current=d.sun;apply();}).catch(()=>apply());
apply();
</script></body></html>
"##;
