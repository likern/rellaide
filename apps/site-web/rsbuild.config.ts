import path from 'node:path';
import {defineConfig} from '@rsbuild/core';
import {pluginSourceBuild} from '@rsbuild/plugin-source-build';

export default defineConfig({
  plugins: [pluginSourceBuild()],
  source: {
    entry: {
      index: './src/register-main.ts',
    },
  },
  html: {
    template: './public/index.html',
  },
  server: {
    port: 3000,
    proxy: {
      '/api': 'http://127.0.0.1:8080',
    },
  },
});

// const root = __dirname;

// export default defineConfig({

//   html: {
//     template: './public/index.html',
//     title: 'Rellabs',
//     mountId: 'app',
//   },

//   server: {
//     port: 3200,
//     strictPort: true,
//   },

//   output: {
//     distPath: {
//       root: 'dist',
//     },
//   },
// });
