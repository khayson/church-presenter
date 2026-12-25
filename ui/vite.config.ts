import { svelte } from '@sveltejs/vite-plugin-svelte'
import { defineConfig } from 'vite'

// https://vite.dev/config/
export default defineConfig({
  plugins: [svelte()],
  // The same port as devUrl in tauri.conf.json. strictPort stops with an error if it is taken;
  // otherwise Vite would move on and Tauri would open whatever other project is using the port.
  server: { port: 1420, strictPort: true },
})
