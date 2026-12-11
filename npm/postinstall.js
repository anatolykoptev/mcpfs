'use strict';
// A failed download must not break `npm install` of a project that merely lists oxmcp:
// the launcher retries on first run and reports the real error then.
require('./lib/install.js')
  .install()
  .catch((e) => {
    console.warn(`oxmcp: binary download failed (${e.message}); it will be retried on first run.`);
  });
