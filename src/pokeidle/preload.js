// Ponte entre a barra da área Pokeidle.io e o area.js.
const { contextBridge, ipcRenderer } = require('electron');
contextBridge.exposeInMainWorld('area', {
  do: (name, ...args) => ipcRenderer.send('pk:do', name, ...args),
  onLayout: cb => ipcRenderer.on('pk:layout', (_, d) => cb(d)),
  onStatus: cb => ipcRenderer.on('pk:status', (_, d) => cb(d)),
  onMetrics: cb => ipcRenderer.on('pk:metrics', (_, d) => cb(d)),
});
