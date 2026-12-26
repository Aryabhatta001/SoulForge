const { BrowserWindow, ipcRenderer } = require('electron');

function createLegacyWindow() {
  const win = new BrowserWindow({
    webPreferences: {
      nodeIntegration: true,
      contextIsolation: false
    }
  });
  win.loadURL('https://example.invalid/app');
  ipcRenderer.send('legacy:run');
  return win;
}

module.exports = { createLegacyWindow };
