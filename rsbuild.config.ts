import {defineConfig} from '@rsbuild/core';

// import {pluginFoo} from './pluginFoo';

// export default {
//   output: {
//     copy: [
//       // `./src/assets/image.png` -> `./dist/assets/image.png`
//       { from: './src/assets', to: 'assets' },
//     ],
//   },
// };
export default defineConfig({
  // source: {
  //   entry: {
  //     default: "./src/index.ts",
  //   },
  // },
  // performance: {
  //   chunkSplit: {
  //     strategy: 'custom',
  //     forceSplitting: {
  //       // Split the 'some-npm-module' into a separate chunk named 'vendor-some-module'
  //       wa: /[\\/]node_modules[\\/]@awesome.me[\\/]webawesome[\\/]/,
  //       // You can add more modules here if needed
  //       // 'vendor-another-module': /[\\/]node_modules[\\/]another-npm-module[\\/]/,
  //     },
  //   },
  // },
  // performance: {
  //   chunkSplit: {
  //     // Use the 'custom' strategy to take full control
  //     // strategy: 'custom',
  //     strategy: 'custom',
  //     // forceSplitting: {
  //     //   // 'vendor-group' is the name of your new combined JS file (e.g., vendor-group.js)
  //     //   'vendor-group': ['react', 'react-dom', 'lodash'],
  //     //   // You can define other custom chunks as well
  //     //   'utils-group': [
  //     //     './src/utils/utility-file-1.js',
  //     //     './src/utils/utility-file-2.js',
  //     //   ],
  //     // },
  //     override: {
  //       cacheGroups: {
  //         webawesome: {
  //           chunks: /@awesome.me/,
  //         },
  //       },
  //     },
  //     // Define manualChunks to group specific imports
  //     // manualChunks: {
  //     //   // 'vendor-group' is the name of your new combined JS file (e.g., vendor-group.js)
  //     //   'vendor-group': ['react', 'react-dom', 'lodash'],
  //     //   // You can define other custom chunks as well
  //     //   'utils-group': [
  //     //     './src/utils/utility-file-1.js',
  //     //     './src/utils/utility-file-2.js',
  //     //   ],
  //     // },
  //   },
  // },
  resolve: {
    // alias: {
    //   "@common": "./src/common",
    // },
  },
  html: {
    template: './src/index.html',
    // template: './index.html',
  },
  // @ts-ignore
  experiments: {
    outputModule: true,
  },
  entry: {},
  output: {
    target: 'web',
    module: true,
    copy: [
      // `./src/assets/image.png` -> `./dist/assets/image.png`
      // {
      //   from: './node_modules/monaco-editor/min/vs/editor/editor.main.css',
      //   to: 'monaco-editor',
      // },
      // {
      //   from: './node_modules/@awesome.me/webawesome/dist/',
      //   to: 'webawesome',
      // },
      // {
      //   from: './node_modules/@awesome.me/webawesome/dist/components/icon/icon.js',
      //   to: 'webawesome',
      // },
      // {
      //   from: './node_modules/@awesome.me/webawesome/dist/components/icon/icon.js',
      //   to: 'webawesome',
      // },
    ],
  },
  source: {
    decorators: {
      version: '2022-03',
    },
  },
  server: {
    port: 7777,
    host: 'localhost',
  },
  // plugins: [pluginFoo()],
});
