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
            for s in crate::userscripts::scripts_for_url_stage(url, false) {
                let _ = wv.evaluate_script(&s);
            }
        }
    }

    pub(crate) fn apply_page_start_scripts(&self, tab_id: u64, url: &str) {
        if self.private || crate::instance::launch_args().safe_mode {
            return;
        }
        let Some(wv) = self.tabs.iter().find(|t| t.id == tab_id).and_then(|t| t.webview.as_ref()) else {
            return;
        };
        for s in crate::userscripts::scripts_for_url_stage(url, true) {
            let _ = wv.evaluate_script(&s);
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

    pub(crate) fn snapshot_session_tabs(&self) -> Vec<crate::storage::SessionTab> {
        self.tabs
            .iter()
            .filter(|t| !t.is_newtab())
            .map(|t| crate::storage::SessionTab {
                title: t.title.clone(),
                url: t.url.clone(),
                pinned: t.pinned,
                workspace_id: t.workspace_id.clone(),
                group_id: t.group_id.clone(),
            })
            .collect()
    }

    pub(crate) fn restore_named_session(&mut self, name: &str) -> usize {
        let Some(sess) = self.store.state.saved_sessions.iter().find(|s| s.name == name).cloned() else {
            return 0;
        };
        let mut opened = 0usize;
        for st in sess.tabs {
            if self.create_tab(st.url).is_ok() {
                opened += 1;
            }
        }
        opened
    }

    pub(crate) fn cycle_tab_group_color(&mut self, id: &str) {
        if let Some(g) = self.store.state.tab_groups.iter_mut().find(|g| g.id == id) {
            g.color = (g.color + 1) % 5;
            self.store.save();
            self.sync_ui();
        }
    }

    pub(crate) fn rename_tab_group(&mut self, id: &str, name: &str) {
        let clean = name.trim();
        if clean.is_empty() {
            return;
        }
        if let Some(g) = self.store.state.tab_groups.iter_mut().find(|g| g.id == id) {
            g.name = clean.to_string();
            self.store.save();
            self.sync_ui();
        }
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
  const rawTxt=(src.innerText||'').trim();
  const words=rawTxt?rawTxt.split(/\s+/).length:0;
  const mins=Math.max(1,Math.round(words/220));
  const ov=document.createElement('div');
  ov.id='__gb_reader';
  ov.style.cssText='position:fixed;inset:0;z-index:2147483646;overflow:auto;background:{bg};color:{fg};font:18px/1.75 Georgia,serif;padding:28px 20px 56px 20px;';
  const bar=document.createElement('div');
  bar.style.cssText='max-width:700px;margin:0 auto 14px auto;display:flex;gap:8px;align-items:center;font:13px sans-serif;';
  let sz=18;
  const box=document.createElement('div');
  box.style.cssText='max-width:700px;margin:0 auto;background:{card};padding:36px 40px;border-radius:12px;';
  function mk(lbl,fn){{const b=document.createElement('button');b.textContent=lbl;b.style.cssText='padding:4px 10px;border-radius:6px;border:1px solid rgba(128,128,128,0.35);background:transparent;color:inherit;cursor:pointer;';b.onclick=fn;bar.appendChild(b);}}
  mk('A-',()=>{{sz=Math.max(14,sz-2);ov.style.fontSize=sz+'px';}});
  mk('A+',()=>{{sz=Math.min(28,sz+2);ov.style.fontSize=sz+'px';}});
  mk('Light',()=>{{ov.style.background='#faf8f4';ov.style.color='#1c1917';box.style.background='#ffffff';}});
  mk('Sepia',()=>{{ov.style.background='#f4ecd8';ov.style.color='#3b2f23';box.style.background='#fbf5e6';}});
  mk('Dark',()=>{{ov.style.background='#141518';ov.style.color='#e7e5e4';box.style.background='#1c1e22';}});
  const meta=document.createElement('span');meta.textContent='~'+mins+' min read';meta.style.marginLeft='auto';meta.style.opacity='0.7';bar.appendChild(meta);
  mk('Close',()=>ov.remove());
  ov.appendChild(bar);
  const h=document.createElement('h1');
  h.textContent=document.title||'Reader View';
  h.style.cssText='font-size:28px;line-height:1.3;margin:0 0 24px 0;';
  box.appendChild(h);
  const blocks=src.querySelectorAll('h2,h3,p,blockquote,li,pre');
  if(blocks.length){{ blocks.forEach(n=>{{ if(n.innerText&&n.innerText.trim().length>20){{ const p=document.createElement(n.tagName==='H2'||n.tagName==='H3'?n.tagName:'p'); p.textContent=n.innerText.trim(); p.style.margin='0 0 16px 0'; box.appendChild(p); }} }}); }}
  else {{ const p=document.createElement('p'); p.textContent=rawTxt; box.appendChild(p); }}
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
