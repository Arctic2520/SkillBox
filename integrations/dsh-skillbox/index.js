// Serve only the current wallpaper through the host's existing local transport.
import {readFile,lstat,writeFile} from "node:fs/promises";
import {homedir} from "node:os";
import {join} from "node:path";
const base=join(homedir(),".dsh","skillbox-wall");
export const inject=["webServer"];
const types={jpg:"image/jpeg",png:"image/png",webp:"image/webp",svg:"image/svg+xml",gif:"image/gif",mp4:"video/mp4",webm:"video/webm"};
let last=0;
export async function serve(req,res){
 const send=(status,type,body)=>{res.writeHead(status,{"Content-Type":type,"Cache-Control":"no-store","X-Content-Type-Options":"nosniff","Cross-Origin-Resource-Policy":"same-origin","Content-Security-Policy":"default-src 'none';style-src 'unsafe-inline'"});res.end(body)};
 const deny=()=>send(404,"text/plain","");
 if(req.method!=="GET"||req.headers["x-skillbox"]!=="wall-v2")return deny();
 if(req.headers["sec-fetch-site"]==="cross-site")return deny();
 try{
 const s=JSON.parse(await readFile(join(base,"state.json"),"utf8"));
 if(req.url.split("?")[0].endsWith("/state")){
 if(Date.now()-last>8000){last=Date.now();await writeFile(join(base,"active"),String(last)).catch(()=>{})}
 return send(200,"application/json",JSON.stringify({key:s.key,opacity:s.opacity,blur:s.blur,motion:s.motion}))
 }
 if(!/^[a-f0-9]{64}\.(png|jpg|webp|gif|svg|webm|mp4)$/.test(s.key))return deny();
 const file=join(base,s.key);
 const stat=await lstat(file);
 if(!stat.isFile()||stat.size>128*1024*1024)return deny();
 send(200,types[s.key.split(".")[1]],await readFile(file))
 }catch{deny()}
}
export function apply(ctx){
 for(const name of ["state","media"])ctx.effect(()=>ctx.webServer.register({kind:"exact",path:"/skillbox-wall/"+name,handler:serve}));
}