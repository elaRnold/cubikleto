import type { NextConfig } from 'next';

// Exportación estática: `next build` genera web/out (HTML, JS, .wasm) y se
// publica en AWS Amplify como sitio estático. La app no necesita servidor:
// el solucionador y la detección de colores corren en el navegador (wasm).
//
// Las cabeceras HTTP (Permissions-Policy para la cámara, etc.) no se pueden
// definir aquí con `output: 'export'`: están en customHttp.yml (Amplify).
const config: NextConfig = {
  output: 'export',
  // /scan → out/scan/index.html: funciona en cualquier hosting estático sin reescrituras.
  trailingSlash: true,
  reactStrictMode: true,
};

export default config;
