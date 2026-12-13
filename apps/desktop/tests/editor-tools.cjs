// Run with Node and Playwright (Chromium installed): node tests/editor-tools.cjs
const { chromium } = require('playwright');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const source = fs.readFileSync(path.join(__dirname, '../ui/index.html'), 'utf8');
const styled = source.replace('<link rel="stylesheet" href="desktop.css">',()=>'<style>'+fs.readFileSync(path.join(__dirname,'../ui/desktop.css'),'utf8')+'</style>');
const html = styled.replace(/init\(\);\s*\}\)\(\);/,
  "init(); window.testIDE={setSb,start(){S.session={at:0};$('#gate').hidden=true;$('#app').hidden=false;go('ide');},go,exportZip,openFile,save,FS:()=>FS};})();");

(async () => {
  const browser = await chromium.launch({executablePath:process.env.CHROME_PATH});
  try {
    const page = await browser.newPage({viewport:{width:1440,height:900}});
    const errors = [];
    page.on('pageerror', err => errors.push(err.message));
    page.setDefaultTimeout(6000);
    await page.addInitScript(() => {
      window.disk={value:'print(1)',calls:[],writes:0};
      window.__TAURI__={core:{invoke:async(command,args)=>{
        if(command==='workspace_pick_directory'||command==='workspace_open_directory')return '/demo';
        if(command==='workspace_list_directory')return [{kind:'file',path:'app.py',size:8}];
        if(command==='workspace_read_file')return disk.value;
        if(command==='workspace_write_file'){
          if(window.offline)throw Error('disk full');
          disk.writes++;disk.value=args.content;return;
        }
        if(command==='terminal_run'){disk.calls.push({...args,onDisk:disk.value});return [0,'<demo>'];}
        throw Error(command);
      }}};
    });
    await page.route('**/*',r=>r.request().url()==='http://localhost:31337/'?
      r.fulfill({contentType:'text/html; charset=utf-8',body:html}):r.abort());
    await page.goto('http://localhost:31337/');
    const editor=page.locator('#code');
    async function start(){
      await page.evaluate(()=>testIDE.start());
      await page.locator('#wsOpen').click();
      await page.getByRole('button',{name:'Открыть файл app.py',exact:true}).click();
      await editor.waitFor();
    }
    await start();
    await editor.fill('');
    await editor.pressSequentially('pri');
    await page.locator('#codeHints [aria-selected=true]').waitFor();
    await editor.press('Tab');
    assert.equal(await editor.inputValue(),'print');
    await editor.fill('local_name = 1\nloc');
    await editor.press('Control+Space');
    await editor.press('Enter');
    assert.equal(await editor.inputValue(),'local_name = 1\nlocal_name');
    await page.evaluate(()=>window.offline=true);
    await editor.fill('print(2)');
    await page.waitForTimeout(650);
    assert.equal(await page.evaluate(()=>disk.writes),0);
    await page.reload();
    await start();
    assert.equal(await editor.inputValue(),'print(1)');
    assert.equal(await editor.isEditable(),false);
    await page.locator('#fileHistory').click();
    assert.equal(await page.locator('#versionView').textContent(),'print(2)');
    await page.locator('#mo').click();
    await page.waitForFunction(()=>disk.value==='print(2)');
    assert.equal(await page.evaluate(()=>Object.keys(localStorage).some(k=>k.startsWith('excodes.draft.'))),false);
    await page.locator('#fileHistory').click();
    assert.equal(await page.locator('#versionView').textContent(),'print(1)');
    await page.locator('#mo').click();
    await page.waitForFunction(()=>disk.value==='print(1)');
    await editor.fill('print(3)');
    await page.locator('[data-sb="terminal"]').click();
    await page.locator('#terminalInput').fill('echo hello');
    await page.locator('#terminalInput').press('Enter');
    await page.waitForFunction(()=>document.querySelector('#terminalOutput').textContent.includes('Код выхода 0'));
    assert.deepEqual(await page.evaluate(()=>disk.calls),[{line:'echo hello',root:'/demo',onDisk:'print(3)'}]);
    assert.ok((await page.locator('#terminalOutput').textContent()).includes('<demo>'));
    await page.locator('#terminalClear').click();
    assert.equal(await page.locator('#terminalOutput').textContent(),'');
    await page.setViewportSize({width:960,height:640});
    await page.locator('#agent').waitFor({state:'hidden'});
    await page.locator('#side').waitFor({state:'hidden'});
    await page.locator('#terminalRun').click({trial:true});
    assert.deepEqual(errors,[]);
    console.log('Passed: Python and local completions, failed save, draft recovery, history restore, terminal and save order.');
  } finally {
    await browser.close();
  }
})().catch(error=>{console.error(error);process.exitCode=1;});
