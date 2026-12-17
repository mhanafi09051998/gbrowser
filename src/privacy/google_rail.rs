//! Hides the vertical rail (G logo, compose pencil, settings gear) Google draws on the left of
//! its search results. Google's class names are obfuscated and change often, so the rail is found
//! by what it is: a tall, narrow, fixed element pinned to the left edge. The left offset that the
//! page reserves for it is removed so results move back to the left.
pub fn applies_to(url: &str) -> bool {
    let Some(host) = super::host_of(url) else {
        return false;
    };
    let is_google = host == "google.com"
        || host.starts_with("www.google.")
        || host.starts_with("google.");
    is_google && url.contains("/search")
}

pub const SCRIPT: &str = r#"(function(){try{
if(window.__gbRail)return;window.__gbRail=1;
function run(){
  var w=0,all=document.body?document.body.querySelectorAll('div,nav,aside,header'):[];
  for(var i=0;i<all.length&&i<4000;i++){
    var e=all[i];if(e.__gbHid)continue;
    var cs=getComputedStyle(e);
    if(cs.position!=='fixed')continue;
    var r=e.getBoundingClientRect();
    if(r.left<=2&&r.width>=40&&r.width<=110&&r.height>=innerHeight*0.7){
      e.style.setProperty('display','none','important');e.__gbHid=1;w=Math.max(w,r.width);
    }
  }
  if(!w)return;
  var tops=document.body.querySelectorAll('body > div, body > div > div, body > div > div > div');
  for(var j=0;j<tops.length;j++){
    var t=tops[j],c=getComputedStyle(t);
    if(Math.abs(parseFloat(c.marginLeft)-w)<3)t.style.setProperty('margin-left','0','important');
    if(Math.abs(parseFloat(c.paddingLeft)-w)<3)t.style.setProperty('padding-left','0','important');
  }
}
var timer=0;function later(){clearTimeout(timer);timer=setTimeout(run,150);}
run();
new MutationObserver(later).observe(document.documentElement,{childList:true,subtree:true});
}catch(e){}})();"#;

#[cfg(test)]
mod tests {
    use super::applies_to;

    #[test]
    fn only_google_search_pages() {
        assert!(applies_to("https://www.google.com/search?q=indah"));
        assert!(applies_to("https://www.google.co.id/search?q=x"));
        assert!(!applies_to("https://www.google.com/"));
        assert!(!applies_to("https://notgoogle.com/search?q=x"));
        assert!(!applies_to("https://example.com/search?q=google.com"));
    }
}
