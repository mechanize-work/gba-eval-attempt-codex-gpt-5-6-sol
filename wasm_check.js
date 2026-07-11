const fs = require('fs');
(async () => {
  const wasm = fs.readFileSync(process.argv[2]);
  const rom = fs.readFileSync(process.argv[3]);
  const {instance} = await WebAssembly.instantiate(wasm, {});
  const e = instance.exports;
  e.emu_init();
  new Uint8Array(e.memory.buffer, e.emu_rom_buffer(), rom.length).set(rom);
  if (!e.emu_load_rom(rom.length)) throw new Error('load failed');
  const frames = Number(process.argv[4]);
  for (let i=0;i<frames;i++) { e.emu_run_frame(); e.emu_audio_samples(); }
  const fb = Buffer.from(new Uint8Array(e.memory.buffer, e.emu_framebuffer(), 240*160*4));
  fs.writeFileSync(process.argv[5], fb);
  if (process.argv[6]) fs.writeFileSync(process.argv[6], JSON.stringify({pc:e.emu_debug_pc(),dispcnt:Number(e.emu_debug_dispcnt()),dma:[0,1,2,3].map(i=>Number(e.emu_debug_dma_writes(i)))}));
})();
