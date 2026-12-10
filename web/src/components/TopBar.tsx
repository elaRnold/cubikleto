'use client';

import Link from 'next/link';
import { usePathname } from 'next/navigation';
import { useApp } from '@/lib/store';
import type { Size } from '@/lib/cube';
import { Logo } from './Logo';
import styles from './TopBar.module.css';

const LINKS = [
  { href: '/', label: 'Resolver' },
  { href: '/scan', label: 'Escanear' },
];

const SIZES: Size[] = [3, 4];

export function TopBar() {
  // Con trailingSlash la ruta llega como /scan/: se normaliza para comparar.
  const pathname = usePathname().replace(/(.)\/$/, '$1');
  const size = useApp((s) => s.size);
  const setSize = useApp((s) => s.setSize);

  return (
    <header className={styles.bar}>
      <Link href="/" className={styles.brand} aria-label="Cubikleto, inicio">
        <Logo className={styles.logo} />
        <span className={styles.wordmark}>CUBIKLETO</span>
      </Link>

      <nav className={styles.nav} aria-label="Principal">
        <ul>
          {LINKS.map((link) => (
            <li key={link.href}>
              <Link href={link.href} aria-current={pathname === link.href ? 'page' : undefined}>
                {link.label}
              </Link>
            </li>
          ))}
        </ul>
      </nav>

      <div className={styles.sizes} role="group" aria-label="Tamaño del cubo">
        {SIZES.map((s) => (
          <button key={s} type="button" aria-pressed={size === s} onClick={() => setSize(s)}>
            {s}×{s}
          </button>
        ))}
      </div>
    </header>
  );
}
