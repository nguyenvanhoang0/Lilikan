//! M3 · Gỡ theo lượt N1. Mọi kiểm tra ghi dùng cùng giao dịch với N1.
use super::*;
use archive::ArchiveOperation;
use rusqlite::Connection;
use std::collections::{HashMap,HashSet};

/// Hai chiều của quan hệ và các thái độ có thể gỡ kèm.
#[derive(Debug)]
pub struct RemovalPreview {
pub relation:Relation,
pub name:String,
pub inverse_name:Option<String>,
pub proposition_id:Option<Uuid>,
pub attitudes:Vec<Relation>,
}

fn attitudes(c:&Connection,r:&Relation)->Result<Vec<Uuid>,AppError>{
let mut q=c.prepare("SELECT relation_id FROM rel_relations JOIN rel_types USING(type_id)
 JOIN objects ON object_id=relation_id WHERE context_id=?1 AND relation_id<>?2
 AND half_edge=1 AND lifecycle='active' AND presence='present'
 AND ((source_id=?3 AND target_id=?4) OR (source_id=?4 AND target_id=?3))
 ORDER BY relation_id")?;
Ok(q.query_map(params![r.context.as_bytes(),r.id.as_bytes(),r.source.as_bytes(),r.target.as_bytes()],|row|uuid(row,0))?.collect::<rusqlite::Result<_>>()?)
}

/// Xem cả khi tắt tính năng. Thiếu quan hệ trả notfound.object.
pub fn preview_removal(v:&Vault,context:Uuid,id:Uuid)->Result<RemovalPreview,AppError>{
v.read(DbFile::Workspace,|c|{
let relation=load(c,context,id)?;
let (name,inverse_name,proposition)=c.query_row("SELECT name,inverse_name,proposition_id FROM rel_relations JOIN rel_types USING(type_id) WHERE context_id=?1 AND relation_id=?2",params![context.as_bytes(),id.as_bytes()],|row|Ok((row.get(0)?,row.get(1)?,row.get::<_,Option<[u8;16]>>(2)?)))?;
let attitudes=attitudes(c,&relation)?.into_iter().map(|key|load(c,context,key)).collect::<Result<_,_>>()?;
Ok(RemovalPreview{relation,name,inverse_name,proposition_id:proposition.map(Uuid::from_bytes),attitudes})
})
}

fn operation(op_id:OpId,root_object_id:Uuid,now:UtcMs)->ArchiveOperation<'static>{
ArchiveOperation{op_id,root_object_id,now,reason:None}
}

// N1 tự đối chiếu gốc và hành động. Khi gửi lại, dùng đúng tập con đã ghi.
fn recorded(tx:&Transaction,op:OpId)->Result<Option<Vec<Uuid>>,AppError>{
let mut q=tx.prepare("SELECT object_id FROM archive_op_items WHERE op_id=?1")?;
let ids:Vec<_>=q.query_map([op.0.as_bytes()],|row|uuid(row,0))?.collect::<rusqlite::Result<_>>()?;
Ok((!ids.is_empty()).then_some(ids))
}

fn replay(tx:&Transaction,req:&ArchiveOperation)->Result<bool,AppError>{
let Some(mut ids)=recorded(tx,req.op_id)? else{return Ok(false)};
ids.retain(|id|*id!=req.root_object_id);
archive::archive(tx,req,&ids)?;
Ok(true)
}

/// Gỡ đúng cặp và thái độ được chọn. Sai tập trả input.invalid, tắt trả module.off.
pub fn remove_relation(v:&Vault,context:Uuid,op_id:OpId,id:Uuid,attitude_ids:&[Uuid],now:UtcMs)->Result<(),AppError>{
v.write(DbFile::Workspace,|tx|{
scope_for(tx,context)?;
let r=load(tx,context,id)?;
let req=operation(op_id,id,now);
if replay(tx,&req)?{return Ok(())}
let mut allowed:HashSet<_>=attitudes(tx,&r)?.into_iter().collect();
if !attitude_ids.iter().all(|i|allowed.remove(i)){return Err(invalid("relation_ids"))}
archive::archive(tx,&req,attitude_ids)
})
}

/// Khôi phục cả lượt. Vi phạm trả input.invalid và quay lui cả sự kiện N1.
pub fn restore_removed(v:&Vault,context:Uuid,op_id:OpId,id:Uuid,now:UtcMs)->Result<(),AppError>{
v.write(DbFile::Workspace,|tx|{
let (scope,world)=scope_for(tx,context)?;
load(tx,context,id)?;
let mut members=Vec::new();
archive::restore(tx,&operation(op_id,id,now),|_,items|{
members.extend(items.iter().map(|o|o.object_id));Ok(())
})?;
// Trước khi N1 đổi trạng thái, đồ thị chưa thấy các cạnh khác trong lượt.
for item in members{
let r=load(tx,context,item)?;
check_object(tx,scope,r.source,"wiki_profile","source_id")?;
check_object(tx,scope,r.target,"wiki_profile","target_id")?;
validate_change(tx,&r,scope,world,SpanSource::Stored)?;
}
Ok(())
})
}
