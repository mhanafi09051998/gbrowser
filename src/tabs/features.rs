use crate::app::BrowserApp;
use crate::privacy;
use std::time::Instant;

impl BrowserApp {
    pub(crate) fn open_devtools(&self) {
        #[cfg(windows)]
        if let Some(wv) = self.active_view() {
            crate::webview_mem::open_devtools(wv);
        }
    }

    pub(crate) fn reopen_in_container(&mut self, tab_id: u64, container_id: String) {
        let Some(url) = self.tabs.iter().find(|t| t.id == tab_id).map(|t| t.url.clone()) else {
            return;
        };
        let _ = self.create_tab_in_container(url, container_id);
    }

    pub(crate) fn apply_page_enhancements(&self, tab_id: u64, url: &str) {
        let Some(wv) = self.tabs.iter().find(|t| t.id == tab_id).and_then(|t| t.webview.as_ref()) else {
            return;
        };
        if let Some(host) = privacy::host_of(url) {
            if self.store.state.force_dark_sites.iter().any(|h| h == &host) {
                let _ = wv.evaluate_script(FORCE_DARK_JS);
            }
        }
        if !self.private && !crate::instance::launch_args().safe_mode {
            for s in crate::userscripts::scripts_for_url(url) {
                let _ = wv.evaluate_script(&s);
            }
        }
    }

    pub(crate) fn start_element_picker(&mut self) {
        self.picker_active = true;
        self.toast = Some(crate::ui::Toast {
            text: "Click any element on the page to block it (Esc to cancel)".into(),
            at: Instant::now(),
        });
        self.run_in_active(ELEMENT_PICKER_JS);
        self.sync_ui();
    }

    pub(crate) fn toggle_reader_mode(&self) {
        self.run_in_active(&reader_js(self.is_light()));
    }

    pub(crate) fn toggle_pip(&self) {
        self.run_in_active(PIP_JS);
    }

    pub(crate) fn capture_screenshot(&mut self) {
        #[cfg(windows)]
        if let Some(wv) = self.active_view() {
            crate::webview_capture::capture_png(wv, self.proxy.clone());
            return;
        }
        self.toast = Some(crate::ui::Toast {
            text: "Open a webpage first to capture a screenshot".into(),
            at: Instant::now(),
        });
        self.sync_ui();
    }

    pub(crate) fn refresh_task_manager(&mut self) {
        let wv = self.tabs.iter().find_map(|t| t.webview.as_ref());
        self.task_rows = crate::task_manager::collect_processes(wv);
        self.sync_ui();
    }
}

pub(crate) fn find_js(text: &str, backwards: bool) -> String {
    let q = serde_json::to_string(text).unwrap_or_else(|_| "\"\"".into());
    format!(
        r#"(function(){{
  const q={q};
  window.find(q,false,{backwards},true);
  if(!q){{ (window.ipc||window.chrome?.webview)?.postMessage('__gb_find:0/0'); return; }}
  const txt=document.body?document.body.innerText:'';
  const re=new RegExp(q.replace(/[.*+?^${{}}()|[\]\\]/g,'\\$&'),'gi');
  let total=0; while(re.exec(txt)) total++;
  let cur=0;
  const sel=window.getSelection();
  if(sel && sel.rangeCount>0 && total>0){{
    const pre=document.createRange();
    if(document.body){{ pre.setStart(document.body,0); pre.setEnd(sel.getRangeAt(0).endContainer,sel.getRangeAt(0).endOffset); cur=(pre.toString().match(re)||[]).length; }}
  }}
  (window.ipc||window.chrome?.webview)?.postMessage('__gb_find:'+cur+'/'+total);
}})();"#,
    )
}

fn reader_js(light: bool) -> String {
    let (bg, fg, card) = if light {
        ("#faf8f4", "#1c1917", "#ffffff")
    } else {
        ("#141518", "#e7e5e4", "#1c1e22")
    };
    format!(
        r#"(function(){{
  const ex=document.getElementById('__gb_reader');
  if(ex){{ ex.remove(); return; }}
  const src=document.querySelector('article,main,[role="main"]')||document.body;
  const ov=document.createElement('div');
  ov.id='__gb_reader';
  ov.style.cssText='position:fixed;inset:0;z-index:2147483646;overflow:auto;background:{bg};color:{fg};font:18px/1.75 Georgia,serif;padding:48px 20px;';
  const box=document.createElement('div');
  box.style.cssText='max-width:700px;margin:0 auto;background:{card};padding:36px 40px;border-radius:12px;';
  const h=document.createElement('h1');
  h.textContent=document.title||'Reader View';
  h.style.cssText='font-size:28px;line-height:1.3;margin:0 0 24px 0;';
  box.appendChild(h);
  const blocks=src.querySelectorAll('h2,h3,p,blockquote,li,pre');
  if(blocks.length){{ blocks.forEach(n=>{{ if(n.innerText&&n.innerText.trim().length>20){{ const p=document.createElement(n.tagName==='H2'||n.tagName==='H3'?n.tagName:'p'); p.textContent=n.innerText.trim(); p.style.margin='0 0 16px 0'; box.appendChild(p); }} }}); }}
  else {{ const p=document.createElement('p'); p.textContent=src.innerText||''; box.appendChild(p); }}
  ov.appendChild(box);
  document.documentElement.appendChild(ov);
}})();"#,
    )
}

const PIP_JS: &str = r#"(function(){
  if(document.pictureInPictureElement){ document.exitPictureInPicture(); return; }
  const vids=[...document.querySelectorAll('video')];
  const v=vids.find(x=>!x.paused)||vids[0];
  if(v && v.requestPictureInPicture){ v.requestPictureInPicture().catch(()=>{}); }
})();"#;

const FORCE_DARK_JS: &str = r#"(function(){
  if(document.getElementById('__gb_force_dark')) return;
  const s=document.createElement('style');
  s.id='__gb_force_dark';
  s.textContent='html{filter:invert(0.92) hue-rotate(180deg)!important;background:#111!important;} img,video,picture,canvas,svg,[style*="background-image"]{filter:invert(1) hue-rotate(180deg)!important;}';
  (document.head||document.documentElement).appendChild(s);
})();"#;

const ELEMENT_PICKER_JS: &str = r#"(function(){
  if(window.__gbPickerActive) return;
  window.__gbPickerActive=true;
  const ov=document.createElement('div');
  ov.style.cssText='position:fixed;pointer-events:none;z-index:2147483647;border:2px solid #2563eb;background:rgba(37,99,235,0.18);display:none;';
  document.documentElement.appendChild(ov);
  function cssSel(el){
    if(el.id && /^[A-Za-z_][A-Za-z0-9_-]*$/.test(el.id)) return '#'+el.id;
    let s=el.tagName.toLowerCase();
    if(typeof el.className==='string'){
      const cls=el.className.trim().split(/\s+/).filter(c=>/^[A-Za-z_][A-Za-z0-9_-]*$/.test(c)).slice(0,2);
      if(cls.length) s+='.'+cls.join('.');
    }
    return s;
  }
  function cleanup(){
    window.__gbPickerActive=false; ov.remove();
    document.removeEventListener('mousemove',onMove,true);
    document.removeEventListener('click',onClick,true);
    document.removeEventListener('keydown',onKey,true);
  }
  function onMove(e){
    const t=e.target; if(!t||t===ov) return;
    const r=t.getBoundingClientRect();
    ov.style.display='block'; ov.style.left=r.left+'px'; ov.style.top=r.top+'px'; ov.style.width=r.width+'px'; ov.style.height=r.height+'px';
  }
  function onClick(e){
    e.preventDefault(); e.stopPropagation();
    const sel=cssSel(e.target);
    e.target.style.setProperty('display','none','important');
    cleanup();
    (window.ipc||window.chrome?.webview)?.postMessage('__gb_pick:'+sel);
  }
  function onKey(e){ if(e.key==='Escape'){ e.preventDefault(); cleanup(); } }
  document.addEventListener('mousemove',onMove,true);
  document.addEventListener('click',onClick,true);
  document.addEventListener('keydown',onKey,true);
})();"#;
