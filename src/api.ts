import { invoke } from '@tauri-apps/api/core';
import type { Beach, Overview } from './types';

export const listBeaches = () => invoke<Beach[]>('list_beaches');

export const getOverview = (beachId: string, refresh: boolean, demo: boolean, offline: boolean) =>
  invoke<Overview>('get_overview', { beachId, refresh, demo, offline });

export const importDataset = (content: string) =>
  invoke<{ imported: string[]; exportedAt: number }>('import_dataset', { content });
