//! Interface-objeto do ARA 548: quadro de cortiça com notas alfinetadas
//! ligadas por barbante vermelho. Clicar numa nota acende os fios dela e
//! abre a ficha ao lado; a busca destaca notas e o "seguir o fio" traça
//! o caminho mais curto entre duas notas. Sem CDN, sem fonte externa.

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 548 — Segundo Cérebro</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:Georgia,serif;background:#5d4630;
background-image:repeating-linear-gradient(0deg,#5d4630 0 46px,#554027 46px 48px);
padding:24px 16px 42px;color:#333}
.mesa{max-width:1120px;margin:auto}
h1{color:#fff3d6;margin:0 0 2px;font-size:30px;text-shadow:0 2px 3px #0009}
.sub{color:#ecd9b8;margin:0 0 16px;font-style:italic}
.ferramentas{display:flex;gap:10px;flex-wrap:wrap;margin-bottom:14px;
font-family:Helvetica,Arial,sans-serif}
.ferramentas input,.ferramentas select{padding:9px 12px;border-radius:6px;
border:1px solid #0006;font-size:15px;background:#fff8dc}
.ferramentas button{padding:9px 16px;border-radius:6px;border:0;cursor:pointer;
background:#b00020;color:#fff;font-size:15px}
.palco{display:grid;grid-template-columns:1.7fr 1fr;gap:20px}
@media(max-width:860px){.palco{grid-template-columns:1fr}}
.quadro{position:relative;height:560px;border:14px solid #8a5a2b;border-radius:6px;
background:#d9ae7c;background-image:radial-gradient(#c89b6a 1.2px,transparent 1.3px);
background-size:14px 14px;box-shadow:0 16px 34px #000a,inset 0 0 40px #8a5a2b55;
overflow:hidden}
.quadro svg{position:absolute;inset:0;width:100%;height:100%}
.nota{position:absolute;width:128px;transform:translate(-50%,-50%) rotate(var(--giro));
background:#fff8dc;padding:16px 9px 8px;box-shadow:0 5px 10px #0006;cursor:pointer;
font-size:12.5px;line-height:1.3;border-top:3px solid #e8d9a0}
.nota b{display:block;font-size:13px;margin-bottom:3px}
.nota .tags{color:#8a5a2b;font-size:11px}
.nota::before{content:"";position:absolute;top:-7px;left:50%;width:14px;height:14px;
border-radius:50%;background:radial-gradient(circle at 35% 30%,#ff8a80,#b00020 65%);
box-shadow:0 3px 4px #0007;transform:translateX(-50%)}
.nota.selecionada{outline:3px solid #b00020;z-index:5}
.nota.vizinha{outline:2.5px dashed #b00020}
.nota.apagada{opacity:.32}
.nota.achada{background:#ffe082}
.nota.no-caminho{background:#ffcdd2;outline:3px solid #b00020;z-index:6}
.ficha{background:#fffdf4;border-radius:4px;box-shadow:0 12px 26px #0008;
padding:22px 24px;min-height:300px;
background-image:repeating-linear-gradient(#fffdf4 0 27px,#dbe7f3 27px 28px)}
.ficha h2{margin:0 0 6px;font-size:23px}
.ficha p{line-height:28px;margin:0;font-size:15.5px}
.ficha .meta{font-family:Helvetica,Arial,sans-serif;font-size:13px;color:#666;
margin-top:14px;line-height:1.7}
.ficha button{font-family:Helvetica,Arial,sans-serif;background:#8a5a2b;color:#fff;
border:0;border-radius:5px;padding:4px 10px;margin:2px;cursor:pointer}
.placar{color:#ecd9b8;font-family:Helvetica,Arial,sans-serif;font-size:14px;margin-top:14px}
.rodape{color:#d8c49c;font-size:13px;font-style:italic;margin-top:8px}
</style></head><body><div class="mesa">
<h1>🧶 ARA 548 — Segundo Cérebro</h1>
<p class="sub">Quadro de cortiça da sua memória: cada papel é uma nota, cada barbante vermelho é um link [[assim]]. Clique numa nota para acender os fios dela.</p>
<div class="ferramentas">
 <input id="busca" type="search" placeholder="Buscar nas notas…" aria-label="Buscar nas notas">
 <select id="de" aria-label="Nota de origem"></select>
 <span style="color:#fff3d6;align-self:center">— fio até —</span>
 <select id="para" aria-label="Nota de destino"></select>
 <button id="seguir">Seguir o fio</button>
</div>
<div class="palco">
 <div class="quadro" id="quadro"><svg id="fios" preserveAspectRatio="none"></svg></div>
 <div class="ficha" id="ficha"><h2>Escolha uma nota</h2>
 <p>Clique num papel alfinetado para ler a nota, ver quem aponta para ela (backlinks) e quais fios saem dela.</p></div>
</div>
<p class="placar" id="placar"></p>
<p class="rodape">Sem IA e sem nuvem: o mapa é contagem e grafo sobre um arquivo Markdown seu (exemplo/notas.md). Sugestões de fio são similaridade de palavras e tags — você decide se liga.</p>
</div>
<script>
const $=id=>document.getElementById(id);
let dados=null,selecionada=null;
const giros=[-3,2,-1.5,3,-2,1.5,-2.5,2.5,-1,3.5,-3.5];
async function carregar(){
 dados=await fetch('/api/demo').then(r=>r.json());
 const q=$('quadro');
 dados.notas.forEach((n,i)=>{
  const el=document.createElement('div');
  el.className='nota';el.id='nota-'+i;
  el.style.left=(n.x*100)+'%';el.style.top=(n.y*100)+'%';
  el.style.setProperty('--giro',(giros[i%giros.length])+'deg');
  el.innerHTML=`<b>${n.titulo}</b>${n.corpo.slice(0,64)}…<div class="tags">${n.tags.map(t=>'#'+t).join(' ')}</div>`;
  el.onclick=()=>selecionar(i);
  q.appendChild(el);
 });
 desenharFios();
 const opcoes=dados.notas.map(n=>`<option>${n.titulo}</option>`).join('');
 $('de').innerHTML=opcoes;$('para').innerHTML=opcoes;
 $('para').selectedIndex=Math.min(4,dados.notas.length-1);
 $('placar').textContent=`${dados.notas.length} notas · ${dados.arestas.length} fios · `+
  `${dados.componentes} grupo(s) · órfãs: ${dados.orfas.join(', ')||'nenhuma'} · `+
  `densidade ${dados.densidade} · tags: ${dados.tags.map(t=>'#'+t.tag+' ('+t.notas+')').join(' ')}`+
  (dados.sugestoes.length?` · fio sugerido: ${dados.sugestoes[0].de} ↔ ${dados.sugestoes[0].para} (${dados.sugestoes[0].similaridade})`:'');
 selecionar(dados.notas.findIndex(n=>n.titulo==='Segundo cérebro'));
}
function desenharFios(destacar=new Set(),caminho=[]){
 const svg=$('fios'),q=$('quadro');
 svg.setAttribute('viewBox',`0 0 ${q.clientWidth} ${q.clientHeight}`);
 const pt=i=>[dados.notas[i].x*q.clientWidth,dados.notas[i].y*q.clientHeight];
 let html='';
 dados.arestas.forEach(([a,b])=>{
  const[x1,y1]=pt(a),[x2,y2]=pt(b);
  const mx=(x1+x2)/2,my=(y1+y2)/2+34;
  const forte=destacar.has(a)&&destacar.has(b);
  html+=`<path d="M${x1},${y1} Q${mx},${my} ${x2},${y2}" fill="none" stroke="#b00020" stroke-width="${forte?4:1.8}" opacity="${destacar.size&&!forte?0.25:0.85}"/>`;
 });
 for(let k=0;k+1<caminho.length;k++){
  const[x1,y1]=pt(caminho[k]),[x2,y2]=pt(caminho[k+1]);
  const mx=(x1+x2)/2,my=(y1+y2)/2+34;
  html+=`<path d="M${x1},${y1} Q${mx},${my} ${x2},${y2}" fill="none" stroke="#4a148c" stroke-width="5" stroke-dasharray="9 5"/>`;
 }
 svg.innerHTML=html;
}
function vizinhos(i){const v=new Set([i]);
 dados.arestas.forEach(([a,b])=>{if(a===i)v.add(b);if(b===i)v.add(a)});return v}
function selecionar(i){
 if(i<0)return;selecionada=i;
 const v=vizinhos(i),n=dados.notas[i];
 dados.notas.forEach((_,j)=>{
  const el=$('nota-'+j);
  el.classList.toggle('selecionada',j===i);
  el.classList.toggle('vizinha',j!==i&&v.has(j));
  el.classList.toggle('apagada',!v.has(j));
  el.classList.remove('no-caminho');
 });
 desenharFios(v);
 const botao=t=>{const j=dados.notas.findIndex(x=>x.titulo===t);
  return j>=0?`<button onclick="selecionar(${j})">${t}</button>`:t};
 $('ficha').innerHTML=`<h2>${n.titulo}</h2><p>${n.corpo.replace(/\[\[([^\]]+)\]\]/g,'<b>[[$1]]</b>')}</p>
 <div class="meta">${n.palavras} palavras · grau ${n.grau} · tags ${n.tags.map(t=>'#'+t).join(' ')||'—'}<br>
 Fios que saem: ${n.links.map(botao).join(' ')||'nenhum'}<br>
 Quem aponta para cá: ${n.backlinks.map(botao).join(' ')||'ninguém ainda'}</div>`;
}
$('busca').oninput=async e=>{
 const termo=e.target.value.trim();
 document.querySelectorAll('.nota').forEach(el=>el.classList.remove('achada'));
 if(!termo)return;
 const r=await fetch('/api/buscar?q='+encodeURIComponent(termo)).then(x=>x.json());
 r.resultados.forEach(res=>{
  const i=dados.notas.findIndex(n=>n.titulo===res.titulo);
  if(i>=0)$('nota-'+i).classList.add('achada');
 });
 if(r.resultados.length){
  const i=dados.notas.findIndex(n=>n.titulo===r.resultados[0].titulo);
  selecionar(i);
  $('nota-'+i).classList.add('achada');
 }
};
$('seguir').onclick=async()=>{
 const r=await fetch(`/api/caminho?de=${encodeURIComponent($('de').value)}&para=${encodeURIComponent($('para').value)}`).then(x=>x.json());
 if(!r.caminho){$('ficha').innerHTML='<h2>Sem fio entre elas</h2><p>Não há caminho ligando essas duas notas — uma delas pode estar órfã no quadro.</p>';return}
 const indices=r.caminho.map(t=>dados.notas.findIndex(n=>n.titulo===t));
 dados.notas.forEach((_,j)=>{
  const el=$('nota-'+j);
  el.classList.toggle('no-caminho',indices.includes(j));
  el.classList.toggle('apagada',!indices.includes(j));
  el.classList.remove('selecionada','vizinha');
 });
 desenharFios(new Set(),indices);
 $('ficha').innerHTML=`<h2>O fio mais curto</h2><p>${r.caminho.join(' → ')}</p>
 <div class="meta">${r.caminho.length-1} fio(s) de distância entre as duas notas.</div>`;
};
window.onresize=()=>desenharFios(selecionada===null?new Set():vizinhos(selecionada));
carregar();
</script></body></html>
"##;
