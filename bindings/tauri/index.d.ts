import type { ActivityRecord, Layout, LayoutActivityRecord, LayoutStartInput, LayoutValues } from 'tauri-plugin-live-activity';
export type { ActivityRecord, Layout, LayoutActivityRecord, LayoutValues };

export interface ActivitySession<Content extends unknown[], Record> {
  start(...content: Content): Promise<Record>;
  update(...content: Content): Promise<Record>;
  end(): Promise<Record>;
}

export function progressActivity(options: { key: string; title: string }):
  ActivitySession<[status: string, progress: number], ActivityRecord>;

/** A layout with the styles its nodes name. */
export interface LayoutContent {
  layout: Layout;
  styles?: LayoutStartInput['styles'];
}

export interface LayoutSession extends ActivitySession<[values: LayoutValues], LayoutActivityRecord> {
  /**
   * Show another layout in the running activity, with every value of that layout. Later updates send its keys.
   * Without `styles` the layout has none. The next `start` shows the handle's own layout again.
   */
  replace(shown: LayoutContent, values: LayoutValues): Promise<LayoutActivityRecord>;
}

export function layoutActivity(options: { key: string } & LayoutContent): LayoutSession;
