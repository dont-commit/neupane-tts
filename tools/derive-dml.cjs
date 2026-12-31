const data=require('fs').readFileSync('models/model.onnx')
function fields(b){
 let i=0,read=()=>{let s=0,x=0;while(i<b.length){const c=b[i++];x|=(c&127)<<s;s+=7;if(c<128)return x}throw Error(i)}
 let a=[]
 while(i<b.length){let tag=read(),t=tag&7,id=tag>>>3,start=i
 if(t===0){a.push([id,read()]);continue}
 let n=t===1?8:t===5?4:t===2?read():null;if(n===null)throw Error(i);a.push([id,b.subarray(i,i+n)]);i+=n
}return a}
function vint(n){const a=[];while(n>127){a.push(n%128+128);n>>>=7}a.push(n);return Buffer.from(a)}
function encode(fields){let bs=[];for(let [i,x] of fields){if(typeof x==="number")bs.push(vint(i*8),vint(x));else{if(typeof x==="string")x=Buffer.from(x);bs.push(vint(i*8+2),vint(x.length),x)}}return Buffer.concat(bs)}
let top=fields(data),g=top.find(z=>z[0]===7)
const changes=[]; const graph=g[1];let nodes=fields(g[1]).flatMap(([i,v])=>{
 if(i!==1)return [[i,v]]
 let n=fields(v),op=String(n.find(z=>z[0]===4)[1])
 if(op!=='ConvTranspose')return [[i,v]]
 let inputs=n.filter(z=>z[0]===1),out=n.find(z=>z[0]===2),name=String(out[1])
 const shape=(a,b,s)=>[1,encode([[1,a],[1,'axis_2'],[2,b],[3,b+'_s'],[4,s]])]
 let pre=inputs.slice(0,2).map(([_,x],j)=>shape(x,name+'_'+j,'Unsqueeze'))
 inputs[0][1]=name+'_0';inputs[1][1]=name+'_1';out[1]=name+'_4'
 for(let a of n.filter(z=>z[0]===5)){let attrs=fields(a[1]),key=String(attrs[0][1]);if(key==='group')continue
 let vals=attrs.filter(z=>z[0]===8).map(z=>z[1])
 vals=key==='pads'?[0,vals[0],0,vals[1]]:[key==='output_padding'?0:1,vals[0]]
 a[1]=encode([[1,key],...vals.map(v=>[8,v]),[20,7]])}
 const rep=[...pre,[1,encode(n)],shape(name+'_4',name,'Squeeze')]; const len=encode([[i,v]]).length; changes.push([v.byteOffset-data.byteOffset+v.length-len,len,encode(rep)]); return rep
})
nodes.push([5,encode([[1,1],[2,7],[7,2],[8,'axis_2']])])
const tail=encode([nodes.at(-1)])
const start=graph.byteOffset-data.byteOffset
changes.push([start+graph.length,0,tail])
let delta=changes.reduce((s,[offset,n,v])=>s+v.length-n,0)
changes.unshift([start-vint(graph.length).length,vint(graph.length).length,vint(graph.length+delta)])
let prev=0,buf=[]
for(const [offset,n,v] of changes){buf.push(data.subarray(prev,offset),v);prev=offset+n}
buf.push(data.subarray(prev))
if(require('crypto').createHash('sha256').update(Buffer.concat(buf)).digest('hex')!=='b2cbf9e8af2f8019e824350067bba11d378e4682605cecc2db1b4f7639568564')throw Error('Unexpected graph')
require('fs').writeFileSync('assets/directml.txt',changes.map(([pos,n,b])=>[pos,n,b.toString('hex')].join(' ')).join('\n'))
