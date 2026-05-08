import { LAMPORTS_PER_SOL } from '@solana/web3.js';

export function solToLamports(value: string): number {
  const sol = Number(value);
  if (!Number.isFinite(sol) || sol <= 0) return 0;
  return Math.floor(sol * LAMPORTS_PER_SOL);
}

export function lamportsToSol(value: number): string {
  return (value / LAMPORTS_PER_SOL).toLocaleString(undefined, {
    maximumFractionDigits: 9,
  });
}

export function shortKey(value?: string | null): string {
  if (!value) return '';
  return `${value.slice(0, 4)}...${value.slice(-4)}`;
}

export function saveKey(name: string, value: string) {
  localStorage.setItem(name, value);
}

export function readKey(name: string) {
  return localStorage.getItem(name) || '';
}

export function clearKey(name: string) {
  localStorage.removeItem(name);
}
