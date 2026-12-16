import { invoke } from '@tauri-apps/api/core';
import type { Beach, Overview } from './types';

export const listBeaches = () => invoke<Beach[]>('list_beaches');

export const getOverview = (beachId: string, refresh: boolean, demo: boolean) =>
  invoke<Overview>('get_overview', { beachId, refresh, demo });
