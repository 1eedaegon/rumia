import type { ActivityRecord, Layout, LayoutActivityRecord, LayoutStartInput, LayoutValues } from 'tauri-plugin-live-activity';
export type { ActivityRecord, Layout, LayoutActivityRecord, LayoutValues };

export interface ActivitySession<Content extends unknown[], Record> {
  start(...content: Content): Promise<Record>;
  update(...content: Content): Promise<Record>;
  end(): Promise<Record>;
}

export function progressActivity(options: { key: string; title: string }):
  ActivitySession<[status: string, progress: number], ActivityRecord>;

export function layoutActivity(options: { key: string; layout: Layout; styles?: LayoutStartInput['styles'] }):
  ActivitySession<[values: LayoutValues], LayoutActivityRecord>;
