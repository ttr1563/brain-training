'use strict';
const el = id => document.getElementById(id);
const canvas = el('space');
const ctx = canvas.getContext('2d');

// Draw the sky on a low-resolution grid so the landscape stays pixel-aligned.
function sky() {
  const w = canvas.width = Math.floor(canvas.clientWidth / 3);
  const h = canvas.height = Math.floor(canvas.clientHeight / 3);
  let seed = 132;
  const random = () => (seed = seed * 16807 % 2147483647) / 2147483647;
  for (let i = 0; i < w*h/220; i++) {
    const x = Math.floor(random()*w), y = Math.floor(random()*h);
    ctx.fillStyle = ['#7e719d','#7466a4','#4b446c','#b9b1ff'][i%4];
    ctx.fillRect(x,y,1,1);
    if (i%24===0) {
      ctx.fillRect(x-1,y,3,1);
      ctx.fillRect(x,y-1,1,3);
      ctx.fillStyle='#fff';
      ctx.fillRect(x,y,1,1);
    }
  }
  for (let i=0;i<4;i++) {
    const x=Math.round(w*random()),y=Math.round(random()*h*.65);
    for(let j=0;j<11;j++) {
      ctx.fillStyle='rgba(176,158,253,'+(11-j)/18+')';
      ctx.fillRect(x+j,y-Math.floor(j/2),1,1);
    }
  }
  const horizon=ctx.createLinearGradient(0,h*.76,0,h);
  horizon.addColorStop(0,'#eb75fe00');
  horizon.addColorStop(1,'#fc69c2');
  ctx.fillStyle=horizon;
  ctx.fillRect(0,0,w,h);
  ['#553484','#332458','#211939','#0c0b19'].forEach((color,k)=>{
    ctx.fillStyle=color;
    for(let x=0;x<w;x++){
      const ridge=Math.abs(Math.sin(x/27+k*2)+.4*Math.sin(x/8+k)+.25*Math.cos(x/5));
      const height=(.45+Math.abs(x/w-.5)*1.3)*(.4+ridge*.6)*(31-6*k);
      ctx.fillRect(x,h-Math.floor(height+random()*2),1,60);
    }
  });
}
sky();
window.addEventListener('resize',sky);

const fleet=el('fleet');
for(let i=0;i<15;i++){
  const enemy=document.createElement('div');
  enemy.className='enemy';
  fleet.append(enemy);
}
const quiz=el('quiz'),choices=el('choices'),beam=el('beam');
let stage,answer,shot;
const pick = n => Math.floor(Math.random()*n);
function question(){
  const a=stage===1?15+pick(10):3+pick(7);
  const b=2+pick(7);
  answer=[a+b,a-b,a*b][stage];
  el('round').textContent='BROWSER DEMO  /  0'+(stage+1)+' OF 03';
  el('formula').textContent=[a,['+','−','×'][stage],b,'= ?'].join(' ');
  el('result').textContent='答えを選んでください。';
  quiz.classList.remove('wrong');
  const values=[answer-1-pick(3),answer+1+pick(4)];
  values.splice(pick(3),0,answer);
  choices.replaceChildren();
  values.forEach(value=>{
    const button=document.createElement('button');
    button.textContent=value;
    button.onclick=()=>fire(value);
    choices.append(button);
  });
  choices.firstChild.focus({preventScroll:true});
}
function fire(value){
  if(value!==answer){
    el('result').textContent='MISS！ もう一度挑戦。';
    quiz.classList.add('wrong');
    return;
  }
  for(const button of choices.children) button.disabled=true;
  quiz.classList.remove('wrong');
  el('result').textContent='HIT！';
  beam.style.setProperty('--reach',[29,47,66][stage]+'%');
  beam.classList.add('hit');
  flight(stage);
}
function flight(index){
  shot=setTimeout(()=>{
    fleet.children[12-index*5].classList.add('dead');
    beam.classList.remove('hit');
    shot=setTimeout(()=>{
      if(++stage<3) return question();
      el('round').textContent='STAGE CLEAR';
      el('prompt').textContent='3問クリア！';
      el('formula').textContent='3 / 3';
      el('result').textContent='次はターミナルで、60秒の連続計算に挑戦。';
      const next=document.createElement('a');
      next.href='#install';
      next.className='primary';
      next.textContent='インストール ↓';
      choices.replaceChildren(next);
      el('exit').textContent='↻ もう一度遊ぶ';
      el('prompt').focus({preventScroll:true});
    },330);
  },130);
}
function reset(play){
  clearTimeout(shot);
  stage=0;
  beam.classList.remove('hit');
  for(const enemy of fleet.children) enemy.classList.remove('dead');
  el('intro').hidden=play;
  quiz.hidden=!play;
  el('prompt').textContent='正解して、脳を撃退！';
  el('exit').textContent='× 体験を終了';
  document.querySelector('.sky').classList.toggle('playing',play);
  if(play) question();
  else el('start').focus({preventScroll:true});
}
el('start').onclick=()=>reset(true);
el('exit').onclick=()=>reset(stage===3);
document.addEventListener('keydown',event=>{
  if(!quiz.hidden && event.key==='Escape') reset(false);
});

const samples={
  calc:['calc --time 60','残り時間に合わせて数字が拡大。Mキーで演出を切り替えられます。'],
  focus:['focus','Q の中に隠れた O を探して、行番号を入力します。'],
  deep:['deep','仮説、根拠、反例、結論を順番に考えます。回答の文章は保存されません。']
};
const tabs=document.querySelectorAll('[data-view]');
for(const tab of tabs) tab.onclick=()=>{
  const id=tab.dataset.view;
  for(const item of tabs) item.setAttribute('aria-pressed',String(item===tab));
  el('sample').src=id+'.svg';
  el('sample').alt=tab.textContent.slice(3)+'のCLI画面例';
  el('sampleCmd').textContent='noutore '+samples[id][0];
  el('caption').textContent=samples[id][1];
};

let dismiss;
for(const button of document.querySelectorAll('.copy button,.list button')){
  const code=(button.closest('.copy') || button).querySelector('code');
  button.setAttribute('aria-label',code.id==='installCommand'?'インストールコマンドをコピー':code.textContent+' をコピー');
  button.onclick=async()=>{
    try{
      await navigator.clipboard.writeText(code.textContent);
      el('notice').textContent='コピーしました';
    }catch{
      const range=document.createRange();
      range.selectNodeContents(code);
      const selection=window.getSelection();
      selection.removeAllRanges();
      selection.addRange(range);
      el('notice').textContent='選択したコマンドをコピーしてください';
    }
    clearTimeout(dismiss);
    dismiss=setTimeout(()=>el('notice').textContent='',2200);
  };
}

// Only offer assets that are already public. Keep the releases link for offline/API errors.
async function downloads(){
  const repo='ttr1563/brain-training';
  const response=await fetch('https://api.github.com/repos/'+repo+'/releases/latest');
  if(!response.ok) return;
  const release=await response.json();
  if(!/^v\d+\.\d+\.\d+$/.test(release.tag_name)) return;
  const select=el('platform');
  const assets=new Map(release.assets.map(asset=>[asset.name,asset.digest]));
  const file=id=>'noutore-'+id+(id==='windows-x64'?'.zip':'.tar.gz');
  for(const option of select.options){
    option.disabled=!/^sha256:[a-f0-9]{64}$/.test(assets.get(file(option.value)));
  }
  const ua=navigator.userAgent;
  const os=/Windows/.test(ua)?'windows':/Macintosh/.test(ua)?'macos':/Linux/.test(ua)?'linux':'';
  const available=Array.from(select.options).filter(option=>!option.disabled);
  if(!available.length) return;
  const cpu=/aarch64|arm64/i.test(ua)?'arm64':'x64';
  select.value=(available.find(o=>o.value===os+'-'+cpu && os!=='macos') ||
    available.find(o=>o.value.startsWith(os)) || available[0]).value;
  function update(){
    const id=select.value, name=file(id);
    const url='https://github.com/'+repo+'/releases/download/'+release.tag_name+'/'+name;
    const hash=assets.get(name).slice(7);
    const win=id==='windows-x64', mac=id.startsWith('macos');
    el('download').href=url;
    el('download').textContent='↓ '+release.tag_name+' をダウンロード';
    el('platformHelp').textContent=win?
      'ZIPを展開し、フォルダー内で PowerShell を開いて .\\noutore.exe を実行します。':
      (mac?'「このMacについて」でチップを確認してください。':'glibc 2.35 以降が目安です。uname -m で x86_64 は x64、aarch64 は ARM64 を選んでください。')+
      ' 展開先のターミナルで ./noutore を実行します。';
    const verify=mac?'shasum -a 256':'sha256sum';
    el('installCommand').textContent=win?
      `& { $ErrorActionPreference='Stop'; $z=Join-Path $env:TEMP "$(New-Guid).zip"; $d=Join-Path $env:LOCALAPPDATA 'noutore\\bin'; try { Invoke-WebRequest -UseBasicParsing '${url}' -OutFile $z; if ((Get-FileHash $z).Hash -ne '${hash}') { throw 'SHA256 mismatch' }; Expand-Archive -LiteralPath $z -DestinationPath $d -Force } finally { Remove-Item -LiteralPath $z -ErrorAction SilentlyContinue }; & "$d\\noutore.exe" }`:
      `(d=$(mktemp -d) && trap 'rm -rf "$d"' EXIT && curl -fsSL '${url}' -o "$d/app" && echo "${hash}  $d/app" | ${verify} -c - && tar -xzf "$d/app" -C "$d" && mkdir -p "$HOME/.local/bin" && install -m 755 "$d/noutore" "$HOME/.local/bin/noutore" && "$HOME/.local/bin/noutore")`;
    el('launch').textContent=win?
      'PowerShell 用です。次回は & "$env:LOCALAPPDATA\\noutore\\bin\\noutore.exe" で起動できます。':
      '次回は ~/.local/bin/noutore で起動できます。コマンド一覧のように使うには ~/.local/bin を PATH に追加してください。';
  }
  select.onchange=update;
  update();
  el('packages').hidden=false;
}
downloads().catch(()=>{ el('packages').hidden=true; });
