import React from 'react';

export default function Welcome({ version }) {
  return (
    <div className="bg-slate-900 text-white font-sans antialiased flex items-center justify-center min-h-screen">
      <div className="text-center p-8 bg-slate-800 rounded-2xl shadow-2xl border border-slate-700">
        <h1 className="text-6xl font-extrabold mb-4 bg-clip-text text-transparent bg-gradient-to-r from-orange-400 to-red-500 drop-shadow-sm">
          ⚛️ Harust Inertia
        </h1>
        <p className="text-xl text-slate-300 font-light tracking-wide mb-8">
          The Modern Monolith: Rust + React.
        </p>

        <div className="space-x-4 flex justify-center">
          <a
            href="https://github.com/ianoit/harust"
            className="px-6 py-3 bg-white text-slate-900 font-semibold rounded-lg hover:bg-slate-200 transition shadow-lg flex items-center"
          >
            Documentation
          </a>
        </div>
        <p className="mt-8 text-sm text-slate-400">
          Inertia.js + Harust Framework Version: {version}
        </p>
      </div>
    </div>
  );
}
