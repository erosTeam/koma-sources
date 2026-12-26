//! Host carries this data only within a single live detail transaction. The
//! source still re-fetches the title and validates the context against the
//! fresh page-state editions; invalid contexts fall back to the fresh state.
use super::*;
fn supported(r:&[u8])->bool {
    let Some(v)=json_object_member(r,b"hostFeatures") else{return false};
    v.starts_with(b"[") && v.ends_with(b"]") && v[1..v.len()-1].split(|c|*c==b',').any(|v|v.trim_ascii()==br#""source_detail_chapter_context_v1""#)
}
pub fn emit(out:&mut [u8],n:&mut usize,req:&[u8],title:&[u8],work:&[u8],good:usize)->Result<(),E>{
    if !supported(req){return Ok(())}
    bytes(out,n,br#", "chapterContext":{"version":1,"sourceVersion":""#)?;
    bytes(out,n,SOURCE_INFO.version.as_bytes())?;bytes(out,n,br#"","work":""#)?;bytes(out,n,work)?;bytes(out,n,br#"","editions":["#)?;
    let mut a=Array::new(required(title,b"comic_ids")?)?;let mut count=0;
    while let Some(v)=a.next()? {
        let id=Identity::new(quoted(v)?)?;
        if count>0{bytes(out,n,b",")?}bytes(out,n,br#"{"id":""#)?;bytes(out,n,id.as_bytes())?;
        let edition=unsafe{EDITIONS[..good].iter().find(|e|e.id.as_bytes()==id.as_bytes())};
        if let Some(e)=edition {bytes(out,n,br#"","available":true,"label":"#)?;q(out,n,&e.label[..e.label_len])?;}
        else {bytes(out,n,br#"","available":false"#)?;}
        bytes(out,n,b"}")?;count+=1;
    }
    bytes(out,n,b"]}")
}
pub fn load(req:&[u8],title:&[u8],work:&[u8],fresh:usize)->Option<usize>{
    if !supported(req){return None}
    let args=args(req).ok()?;if member(args,b"chapterId").ok()?.is_some(){return None}
    let ctx=member(args,b"chapterContext").ok()??;
    if member(ctx,b"version").ok()??!=b"1" || text(ctx,b"sourceVersion").ok()?!=SOURCE_INFO.version.as_bytes() || text(ctx,b"work").ok()?!=work {return None}
    if fresh > 512 {return None}
    let mut originals=Array::new(required(title,b"comic_ids").ok()?).ok()?;
    let mut sent=Array::new(required(ctx,b"editions").ok()?).ok()?;let mut total=0;let mut good=0;
    loop {let a=originals.next().ok()?;let b=sent.next().ok()?;match (a,b){(None,None)=>break,(Some(a),Some(b))=>{
        let ident=Identity::new(quoted(a).ok()?).ok()?;
        if text(b,b"id").ok()?!=ident.as_bytes() || total>=512{return None}
        total+=1;
        let fresh_edition=unsafe{EDITIONS[..fresh].iter().find(|e|e.id.as_bytes()==ident.as_bytes()).copied()};
        match member(b,b"available").ok()?? {
            b"false"=>{if member(b,b"label").ok()?.is_some() || fresh_edition.is_some(){return None}},
            b"true"=>{let fresh_edition=fresh_edition?;let raw=text(b,b"label").ok()?;let mut label=[0u8;512];let len=unescape(raw,&mut label).ok()?.len();if fresh_edition.label[..fresh_edition.label_len]!=label[..len]{return None} good+=1;},
            _=>return None,
        }
    },_=>return None}}
    if good!=fresh {return None}
    Some(fresh)
}
