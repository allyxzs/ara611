//! Interface-objeto do ARA 611: caixa de correio com bandeirinhas e carteiro.

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 611 · Notificações Inteligentes</title>
<style>
*{box-sizing:border-box}body{margin:0;color:#3e2723;
font-family:Georgia,'Times New Roman',serif;
background:linear-gradient(180deg,#bfe0ea 0 52%,#8fbf7f 52% 100%);min-height:100vh}
.rua{max-width:1120px;margin:0 auto;padding:24px 18px 44px}
h1{margin:0;font-size:32px;color:#7b241c;text-shadow:0 2px 0 #fff8}
.slogan{font-style:italic;margin:6px 0 18px;color:#4e342e}
.cena{display:grid;grid-template-columns:330px 1fr;gap:26px;align-items:start}
.poste{width:26px;height:190px;background:linear-gradient(90deg,#6d4c41,#4e342e);
margin:0 auto;border-radius:4px}
.caixa{background:linear-gradient(180deg,#c0392b,#922b21);border:4px solid #641e16;
border-radius:90px 90px 14px 14px;padding:34px 24px 22px;color:#fdf2e9;position:relative;
box-shadow:inset 0 10px 0 #ffffff33,0 8px 0 #0003;text-align:center}
.caixa .boca{height:16px;background:#2b0f0b;border-radius:8px;margin:14px 8px;
box-shadow:inset 0 3px 6px #000}
.caixa h2{margin:0;letter-spacing:2px;text-transform:uppercase;font-size:17px}
.bandeira{position:absolute;right:-16px;top:64px;width:14px;height:118px;background:#7e5109;
transform-origin:bottom;transition:transform .6s}
.bandeira i{position:absolute;left:12px;top:0;width:74px;height:42px;background:#f39c12;
border:3px solid #7e5109;border-radius:0 8px 8px 0;display:block}
body.aviso .bandeira{transform:rotate(0deg)}
.bandeira{transform:rotate(72deg)}
.carteiro{font-size:15px;background:#fdf6e3;border:3px solid #8d6e63;border-radius:12px;
padding:12px 16px;margin-top:16px;line-height:1.55}
.carteiro b{color:#7b241c}
.fichas{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px;margin-bottom:16px}
.ficha{background:#fdf6e3;border:2px dashed #a1887f;border-radius:6px;padding:10px 12px;text-align:center}
.ficha b{display:block;font-size:30px}.ficha span{font-size:12px;letter-spacing:1px;text-transform:uppercase}
.carta{background:#fffdf4;border:2px solid #d7ccc8;border-left:10px solid #bdbdbd;
border-radius:4px;padding:9px 13px;margin:8px 0;box-shadow:0 2px 0 #0002;font-size:14.5px}
.carta small{color:#8d6e63;display:block}
.carta.entregar{border-left-color:#c0392b}.carta.agrupar{border-left-color:#e67e22}
.carta.digest{border-left-color:#b7950b}.carta.adiar{border-left-color:#2e5f7a}
.carta.silenciar{border-left-color:#5d6d7e;opacity:.72}
.selo{float:right;font-size:11px;letter-spacing:1px;text-transform:uppercase;
border:2px solid currentColor;border-radius:4px;padding:2px 7px;transform:rotate(3deg)}
form{background:#fdf6e3;border:3px solid #8d6e63;border-radius:12px;padding:16px;margin-top:18px}
form h2{margin:0 0 10px;font-size:18px;color:#7b241c}
.linha{display:flex;gap:9px;flex-wrap:wrap}
input,select{font-family:inherit;font-size:15px;padding:9px;border:2px solid #a1887f;
border-radius:6px;background:#fffdf4}
input[name=assunto]{flex:1;min-width:190px}
button{background:#c0392b;color:#fff;border:3px solid #641e16;border-radius:8px;
font-family:inherit;font-weight:bold;font-size:15px;padding:10px 18px;cursor:pointer;
box-shadow:0 4px 0 #641e16}
button:active{transform:translateY(3px);box-shadow:0 1px 0 #641e16}
.rodape{font-style:italic;color:#4e342e;margin-top:20px;font-size:13.5px}
@media(max-width:820px){.cena{grid-template-columns:1fr}}
</style></head><body><div class="rua">
<h1>ARA 611 · Caixa de Correio Inteligente</h1>
<p class="slogan">Notificações Inteligentes — os alertas certos, sem spam.
A bandeirinha só levanta quando vale a pena sair de casa.</p>
<div class="cena">
<div>
<div class="caixa"><h2>Correio</h2><div class="boca"></div>
<div id="resumo-caixa">16 cartas avaliadas na demo</div>
<div class="bandeira"><i></i></div></div>
<div class="poste"></div>
<div class="carteiro"><b>O carteiro explica:</b> silêncio das 22:00 às 07:00,
limite de 3 avisos por hora em cada canal, mesmo remetente em 30 min vira um
aviso só, prioridade baixa vai para o resumo e duplicada é silenciada.
Urgente e VIP (chefe, mae, banco) furam a fila. Códigos viram ••••3920.</div>
</div>
<div>
<div class="fichas" id="fichas"></div>
<div id="cartas"></div>
<form id="nova"><h2>Postar um aviso de teste</h2>
<div class="linha">
<input name="hora" type="time" value="09:00" required>
<select name="canal"><option>email</option><option>chat</option><option>sms</option><option>app</option></select>
<select name="prioridade"><option>baixa</option><option selected>normal</option><option>alta</option><option>urgente</option></select>
<input name="remetente" placeholder="remetente" value="cliente" required>
<input name="assunto" placeholder="assunto" value="Nova proposta" required>
<button type="submit">Postar na caixa</button></div></form>
</div></div>
<p class="rodape">Tudo local e offline: nenhum canal real é acionado sem URL/credencial
que você indicar explicitamente. A demo é uma simulação rotulada, com dados de exemplo.</p>
</div>
<script>
let eventos=[];
const rotulos={entregar:'entregar agora',agrupar:'agrupar',digest:'resumo',adiar:'adiar p/ 07:00',silenciar:'silenciar'};
function mostrar(d){
  document.getElementById('fichas').innerHTML=
    Object.entries(d.contagens).map(([a,n])=>'<div class="ficha"><b>'+n+'</b><span>'+rotulos[a]+'</span></div>').join('');
  document.getElementById('cartas').innerHTML=d.decisoes.map(x=>
    '<div class="carta '+x.acao+'"><span class="selo">'+rotulos[x.acao]+'</span>'+
    '<b>'+x.hora+'</b> · '+x.canal+' · '+x.remetente+' — '+x.assunto+
    '<small>'+x.motivo+'</small></div>').join('');
  document.body.classList.toggle('aviso', d.contagens.entregar>0);
}
async function avaliar(){
  const r=await fetch('/api/avaliar',{method:'POST',headers:{'Content-Type':'application/json'},
    body:JSON.stringify({eventos})});
  mostrar(await r.json());
}
async function carregar(){
  const d=await (await fetch('/api/demo')).json();
  eventos=d.eventos; mostrar(d);
}
document.getElementById('nova').onsubmit=async ev=>{
  ev.preventDefault();
  const f=new FormData(ev.target);
  eventos.push({hora:f.get('hora'),canal:f.get('canal'),prioridade:f.get('prioridade'),
    remetente:f.get('remetente'),assunto:f.get('assunto')});
  await avaliar();
};
carregar();
</script></body></html>
"##;
