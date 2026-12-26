import {test,expect} from "@playwright/test";
import {installSampleHook,sampleIpc} from "./support/sample-ipc.js";
import {readFileSync} from "node:fs";
const w=JSON.parse(readFileSync(new URL("../src/lib/samples/workspace.json",import.meta.url),"utf8"));
const story=w.stories[0].story_id;
const url="#/p/journey?story="+story;
const ipc=p=>sampleIpc((run,arg)=>p.evaluate(run,arg));
const calls=async(p,c)=>(await ipc(p).calls()).filter(x=>x.command===c).map(x=>x.req);
const milestones=p=>p.getByRole("tab",{name:"Cột mốc"}).click();
const button=(p,name)=>p.getByRole("button",{name,exact:true});
const create=async p=>{
await button(p,"Tạo cột mốc…").click();
await p.getByLabel("Tên cột mốc").fill("Xong Quyển 1");
await button(p,"Lưu cột mốc").click()
};
const command=async(p,name)=>{
await button(p,"Lệnh cho cột mốc Xong Quyển 1").click();
await p.getByRole("menuitem",{name,exact:true}).click()
};
test.beforeEach(async({page})=>{
await page.addInitScript(installSampleHook);
await page.clock.setFixedTime(new Date(2026,11,1,12));
});
test("story opens a week and preserves hidden pin across undo and reload",async({page:p})=>{
await p.goto("/#/story/"+story);
await p.getByText("Hành trình viết",{exact:true}).first().click();
await expect(p).toHaveURL(new RegExp(url.replace("?","\\?")));
await expect(p.getByRole("listitem").filter({hasText:"Cầu Bến Gió"})).toContainText("22 phút");
expect(await calls(p,"jourSessionList")).toEqual([{filter:"all",from_day:"2026-11-25",through_day:"2026-12-01"}]);
await expect(p.getByRole("tab")).toHaveCount(2);
await milestones(p);await create(p);
await expect(p.locator("[data-toast]")).not.toContainText("Hoàn tác");
await command(p,"Ghim ở Thư viện");await expect(p.getByRole("listitem").filter({hasText:"Xong Quyển 1"})).toContainText(/ghim/i);
await p.reload();await milestones(p);
await command(p,"Ẩn cột mốc");await button(p,"Hoàn tác").click();
await expect(p.getByRole("listitem").filter({hasText:"Xong Quyển 1"})).toContainText(/ghim/i);
expect((await calls(p,"jourMilestoneHiddenSet")).map(x=>x.hidden)).toEqual([true,false]);
await p.reload();await milestones(p);await expect(button(p,"Lệnh cho cột mốc Xong Quyển 1")).toBeVisible();
});
test("lost reply retries same operation",async({page:p})=>{
await p.goto("/"+url);await milestones(p);
await ipc(p).fail("jourMilestoneCreate",1,"op.timeout",{after:true});
await create(p);await button(p,"Thử lại").click();
await expect(button(p,"Lệnh cho cột mốc Xong Quyển 1")).toHaveCount(1);
const requests=await calls(p,"jourMilestoneCreate");
expect(requests).toEqual([requests[0],requests[0]]);
expect(requests[0]).toMatchObject({name:"Xong Quyển 1",scope:{story}});
});
async function patch(p,faults){
await p.addInitScript(items=>{globalThis.lilikanSample={calls:[],held:[],faults:items}},faults);
}
test("500 sessions resolve only visible contexts and notes",async({page:p})=>{
await p.setViewportSize({width:840,height:720});
const other=w.stories[1].story_id;
const sessions=Array.from({length:500},(_,i)=>({...w.act_sessions[0],session_id:String(i),scope_id:i?other:story,doc_id:i? w.act_sessions[0].doc_id:null,started_utc_ms:+new Date(2026,10,30,23,48),local_day:"2026-11-30",ended_utc_ms:+new Date(2026,11,1,0,13),active_ms:null,end_estimated:true,targets:[],note_count:i?0:2}));
await patch(p,[{command:"jourSessionList",callNumber:1,patch:{sessions}},{command:"jourNoteList",callNumber:1,patch:{notes:[{body:"Một"},{body:"Hai"}]}}]);
await p.goto("/"+url);
const first=p.getByRole("listitem").filter({hasText:"Tài liệu không còn trong kho"}).first();
await expect(first).toContainText("30/11 · 23:48");
await expect(first).toContainText("01/12 · ~00:13");
await expect(first).toContainText("Chưa đo");
await expect(first).toContainText("Hai");
expect(await calls(p,"libDocPlaceGet")).toHaveLength(0);
await p.getByRole("combobox",{name:"Phạm vi"}).click();await p.getByRole("option",{name:"Tất cả"}).click();
await expect.poll(async()=> (await calls(p,"libDocPlaceGet")).length).toBe(1);
expect((await calls(p,"libStoryGet")).filter(r=>r.story_id===other)).toHaveLength(1);
expect(await calls(p,"jourSessionList")).toHaveLength(1);
expect(await first.evaluate(el=>el.scrollWidth<=el.clientWidth && el.offsetHeight>=50 && el.children[0].getBoundingClientRect().right<=el.children[1].getBoundingClientRect().left)).toBeTruthy();
});
for(const mode of ["empty","off","read-only","error"]) test("journal "+mode,async({page:p})=>{
await patch(p,mode==="error"?[{command:"jourSessionList",callNumber:1,code:"db.busy"}]:mode==="off"?[{command:"cfgScopeGet",callNumber:1,patch:{features:{"jour.goal":{value:false}}}}]:mode==="empty"?[{command:"jourSessionList",callNumber:1,patch:{sessions:[]}}]:[]);
await p.goto((mode==="read-only"?"/?vault=read-only":"/")+url);
if(mode==="error")await button(p,"Thử lại").click();
await expect(p.getByRole("tabpanel")).toContainText(mode==="empty"?"Chưa có phiên được ghi.":"Cầu Bến Gió");
await milestones(p);
if(mode==="off"||mode==="read-only")await expect(button(p,"Tạo cột mốc…")).toBeDisabled();
else await expect(button(p,"Tạo cột mốc…")).toBeEnabled()
});
