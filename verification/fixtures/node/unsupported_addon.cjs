const axios = require('axios');
const native = require('./build/binding.node');

function loadRemote(url) {
  return { client: axios, addon: native, url };
}

module.exports = { loadRemote };
