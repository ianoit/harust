import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

export default defineConfig({
    plugins: [react()],
    build: {
        outDir: 'public/build',
        manifest: true,
        rollupOptions: {
            input: {
                app: 'resources/css/app.css',
                js: 'resources/js/app.jsx',
            },
        },
    },
    server: {
        port: 5173,
        strictPort: true,
    }
});
