'use client';

import { useEffect } from 'react';
import { useApp } from '@/lib/store';
import { callCore } from '@/lib/core/client';

/**
 * Rehidrata el estado guardado tras montar (evita diferencias con el HTML del
 * servidor) y prepara las tablas del solver en segundo plano.
 */
export function StoreHydrator() {
  useEffect(() => {
    void useApp.persist.rehydrate();
    callCore('warmUp', { n: 3 }).catch(() => {});
  }, []);
  return null;
}
