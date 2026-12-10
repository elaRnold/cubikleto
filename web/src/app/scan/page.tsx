import type { Metadata } from 'next';
import { ScanScreen } from '@/components/scan/ScanScreen';

export const metadata: Metadata = {
  title: 'Escanea tu cubo · Cubikleto',
};

export default function ScanPage() {
  return <ScanScreen />;
}
