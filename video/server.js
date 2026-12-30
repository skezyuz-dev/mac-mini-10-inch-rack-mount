// Serves this folder on loopback only and saves what the page posts. Run: node server.js <port>
const http=require('http'),fs=require('fs'),path=require('path');const T={'.html':'text/html','.js':'text/javascript','.json':'application/json'};
http.createServer((q,r)=>{const n=path.basename(new URL(q.url,'http://x').pathname);
 if(q.method==='POST'){const c=[];q.on('data',d=>c.push(d)).on('end',()=>{const b=Buffer.concat(c);if(n==='log'){fs.appendFileSync('page.log',b+'\n')}else fs.writeFileSync(path.join('out',n),b);r.end('ok')});return}
 fs.readFile(n,(e,b)=>{if(e){r.statusCode=404;return r.end()}r.setHeader('content-type',T[path.extname(n)]||'application/octet-stream');r.end(b)})}).listen(+process.argv[2],'127.0.0.1');
