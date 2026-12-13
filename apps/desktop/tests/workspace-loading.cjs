// Run with Node and Playwright (Chromium installed): node tests/workspace-loading.cjs
const { chromium } = require('playwright');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const source = fs.readFileSync(path.join(__dirname, '../ui/index.html'), 'utf8');
const html = source.replace(/init\(\);\s*\}\)\(\);/,
  "init(); window.testIDE={start(){S.session={at:0};$('#gate').hidden=true;$('#app').hidden=false;go('ide');},go,exportZip,openFile,save,FS:()=>FS};})();");

(async () => {
  const browser = await chromium.launch({executablePath:process.env.CHROME_PATH});
  try {
    const page = await browser.newPage({viewport:{width:1440,height:900}});
    const errors = [];
    page.on('pageerror', err => errors.push(err.message));
    page.setDefaultTimeout(6000);
    await page.addInitScript(() => {
      window.reads = [];
      const files = Array.from({length:100},(_,i)=>'file'+i+'.txt');
      window.__TAURI__ = {core:{invoke:async (command,args)=>{
        if(command==='workspace_pick_directory'||command==='workspace_open_directory')return '/demo';
        if(command==='workspace_list_directory')return files.map(path=>({path,kind:'file',size:12}))
          .concat({path:'large.txt',kind:'file',size:6000000});
        if(command==='workspace_read_file'){
          reads.push(args.path);
          if(args.path==='file0.txt')await new Promise(resolve=>window.releaseFirst=resolve);
          if(args.path==='file3.txt'&&!window.retry)throw Error('Permission denied');
          return 'content '+args.path;
        }
        throw Error(command);
      }}};
    });
    await page.route('**/*',r=>r.request().url()==='http://localhost:31337/'?
      r.fulfill({contentType:'text/html; charset=utf-8',body:html}):r.abort());
    await page.goto('http://localhost:31337/');
    await page.evaluate(()=>testIDE.start());
    await page.locator('#wsOpen').click();
    const file = i=>page.getByRole('button',{name:'Открыть файл file'+i+'.txt',exact:true});
    await file(0).waitFor();
    assert.deepEqual(await page.evaluate(()=>reads),[]);
    assert.equal(await page.locator('#tree .tree-open').count(),100);
    await file(0).click();
    await page.waitForFunction(()=>!!window.releaseFirst);
    await file(1).click();
    await page.waitForFunction(()=>document.querySelector('#code').value==='content file1.txt');
    await page.evaluate(()=>releaseFirst());
    await page.waitForFunction(()=>testIDE.FS().read('file0.txt')==='content file0.txt');
    assert.equal(await page.locator('#code').inputValue(),'content file1.txt');
    await file(1).click();
    assert.equal(await page.evaluate(()=>reads.length),2);
    const download = page.waitForEvent('download');
    await page.evaluate(()=>testIDE.exportZip(['file2.txt']));
    const zip = fs.readFileSync(await (await download).path());
    assert.ok(zip.includes(Buffer.from('content file2.txt')));
    assert.equal(await page.evaluate(()=>reads.length),3);
    await file(3).click();
    assert.equal(await page.locator('#code').inputValue(),'content file1.txt');
    await page.evaluate(()=>window.retry=true);
    await file(3).click();
    await page.waitForFunction(()=>document.querySelector('#code').value==='content file3.txt');
    await page.evaluate(()=>testIDE.go('find'));
    await page.locator('#findQ').fill('content file99.txt');
    await page.locator('#findBody [data-p="file99.txt"]').click();
    assert.equal(await page.locator('#code').inputValue(),'content file99.txt');
    assert.equal(await page.evaluate(()=>reads.length),101); // 100 files plus one retry
    assert.deepEqual(errors,[]);
    console.log('Passed: lazy open, stale click, cached read, selected ZIP, failed read, retry, full search.');
  } finally {
    await browser.close();
  }
})().catch(error=>{console.error(error);process.exitCode=1;});
