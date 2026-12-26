const fs = require('node:fs');
const path = require('path');

function readConfig() {
  const dir = process.env.APP_DIR || '.';
  return fs.readFileSync(path.join(dir, 'config.json'), 'utf8');
}

module.exports = { readConfig };
