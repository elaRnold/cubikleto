import type { Metadata, Viewport } from 'next';
import { Chakra_Petch, Share_Tech_Mono } from 'next/font/google';
import { TopBar } from '@/components/TopBar';
import { StoreHydrator } from '@/components/StoreHydrator';
import './globals.css';

const chakra = Chakra_Petch({
  subsets: ['latin'],
  weight: ['400', '500', '600', '700'],
  variable: '--font-chakra-petch',
  display: 'swap',
});

const shareTech = Share_Tech_Mono({
  subsets: ['latin'],
  weight: '400',
  variable: '--font-share-tech-mono',
  display: 'swap',
});

export const metadata: Metadata = {
  title: 'Cubikleto · Resuelve tu cubo de Rubik',
  description:
    'Fotografía tu cubo 3×3 o 4×4, deja que la página lea sus colores y sigue cada giro de la solución en 3D.',
};

export const viewport: Viewport = {
  themeColor: '#0b0b1a',
  width: 'device-width',
  initialScale: 1,
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="es" className={`${chakra.variable} ${shareTech.variable}`}>
      <body>
        <StoreHydrator />
        <div className="app">
          <TopBar />
          {children}
        </div>
      </body>
    </html>
  );
}
