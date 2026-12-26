const { BrowserWindow, Menu, ipcMain } = require('electron');

function createMainWindow() {
  const win = new BrowserWindow({
    webPreferences: {
      nodeIntegration: false,
      contextIsolation: true
    }
  });
  win.loadFile('index.html');
  Menu.buildFromTemplate([{ label: 'File' }]);
  ipcMain.handle('job:status', async () => ({ ok: true }));
  return win;
}

module.exports = { createMainWindow };
