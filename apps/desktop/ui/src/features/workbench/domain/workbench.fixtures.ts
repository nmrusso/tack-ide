/**
 * A project's pane arrangement exactly as the T87 grid saved it (local storage, `paneLayout.<root>`):
 * four sessions (`s-b` to be gone when it is restored), an empty pane, the diff, nested splits, the
 * `s-c` pane focused and maximized. Restoring it must keep working unchanged.
 */

interface SavedPanel {
  readonly id: string;
  readonly contentComponent: string;
  readonly title: string;
}

interface SavedLayout {
  readonly grid: unknown;
  readonly panels: Readonly<Record<string, SavedPanel>>;
  readonly activeGroup: string;
}

/** The stored text (local storage `tack-ide.paneLayout.<root>`). */
const STORED = "{\"version\":1,\"value\":{\"grid\":{\"root\":{\"type\":\"branch\",\"data\":[{\"type\":\"leaf\",\"data\":{\"views\":[\"s-a\"],\"activeView\":\"s-a\",\"id\":\"pane-fabc1f86-d655-41ff-9fb8-6828c008581c\"},\"size\":100},{\"type\":\"branch\",\"data\":[{\"type\":\"leaf\",\"data\":{\"views\":[\"s-c\"],\"activeView\":\"s-c\",\"id\":\"pane-cdc91dd8-161f-4734-9b48-cf1454af6753\"},\"size\":100},{\"type\":\"leaf\",\"data\":{\"views\":[\"s-b\"],\"activeView\":\"s-b\",\"id\":\"pane-ce74da16-cdfe-42f4-b7ba-591257e23494\"},\"size\":100},{\"type\":\"branch\",\"data\":[{\"type\":\"leaf\",\"data\":{\"views\":[\"s-d\"],\"activeView\":\"s-d\",\"id\":\"pane-1c9d4160-4b60-420e-916f-c65af04d7edd\"},\"size\":100},{\"type\":\"leaf\",\"data\":{\"views\":[\"empty-pane:ff1495c2-5c4b-48d7-8d76-1efdc6cb5afb\"],\"activeView\":\"empty-pane:ff1495c2-5c4b-48d7-8d76-1efdc6cb5afb\",\"id\":\"pane-7187a569-cf27-40a2-8d64-700671de6ff3\"},\"size\":100},{\"type\":\"leaf\",\"data\":{\"views\":[\"diff:changes\"],\"activeView\":\"diff:changes\",\"id\":\"pane-bc72d0f9-0276-4965-b3e9-3ea326c15bc2\"},\"size\":100}],\"size\":100}],\"size\":300}],\"size\":100},\"width\":100,\"height\":100,\"orientation\":\"HORIZONTAL\",\"maximizedNode\":{\"location\":[1,0]}},\"panels\":{\"s-a\":{\"id\":\"s-a\",\"contentComponent\":\"session\",\"tabComponent\":\"props.defaultTabComponent\",\"title\":\"Claude 1\"},\"s-c\":{\"id\":\"s-c\",\"contentComponent\":\"session\",\"tabComponent\":\"props.defaultTabComponent\",\"title\":\"Codex 1\"},\"s-b\":{\"id\":\"s-b\",\"contentComponent\":\"session\",\"tabComponent\":\"props.defaultTabComponent\",\"title\":\"review\"},\"s-d\":{\"id\":\"s-d\",\"contentComponent\":\"session\",\"tabComponent\":\"props.defaultTabComponent\",\"title\":\"docs\"},\"empty-pane:ff1495c2-5c4b-48d7-8d76-1efdc6cb5afb\":{\"id\":\"empty-pane:ff1495c2-5c4b-48d7-8d76-1efdc6cb5afb\",\"contentComponent\":\"empty\",\"tabComponent\":\"props.defaultTabComponent\",\"title\":\"Empty pane\"},\"diff:changes\":{\"id\":\"diff:changes\",\"contentComponent\":\"diff\",\"tabComponent\":\"props.defaultTabComponent\",\"title\":\"Diff of src/app.ts\"}},\"activeGroup\":\"pane-cdc91dd8-161f-4734-9b48-cf1454af6753\"}}";

export const SAVED_LAYOUT_V1 = {
  stored: STORED,
  /** The arrangement inside the stored envelope (`{ version, value }`). */
  value: (JSON.parse(STORED) as { value: SavedLayout }).value,
  /** Its panes in the grid's order, with the panel each shows. */
  panes: [
    ["pane-fabc1f86-d655-41ff-9fb8-6828c008581c", "s-a"],
    ["pane-cdc91dd8-161f-4734-9b48-cf1454af6753", "s-c"],
    ["pane-ce74da16-cdfe-42f4-b7ba-591257e23494", "s-b"],
    ["pane-1c9d4160-4b60-420e-916f-c65af04d7edd", "s-d"],
    ["pane-7187a569-cf27-40a2-8d64-700671de6ff3", "empty-pane:ff1495c2-5c4b-48d7-8d76-1efdc6cb5afb"],
    ["pane-bc72d0f9-0276-4965-b3e9-3ea326c15bc2", "diff:changes"],
  ] as const satisfies readonly (readonly [string, string])[],
};
