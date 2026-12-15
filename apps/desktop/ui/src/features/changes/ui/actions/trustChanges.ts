import { getFolderTrust, type ProjectTrustChange } from "@/features/projects";
import { diffDirectories } from "../../domain/diffSources";
import { useChangesStore } from "../stores/changesStore";
import { useFileStatusStore } from "../stores/fileStatusStore";
import { usePushedChangesStore } from "../stores/pushedChangesStore";

/**
 * A project was trusted or its trust taken back: git reads its folders differently from now on, so
 * what shows them is read again (the lists, the comparison, the open diff, the pull requests' files, the
 * file status and with it the gutters). What is shown stays until the new answer. Other projects' folders are left alone; one
 * the backend cannot say anything about is read again too.
 */
export async function reloadAfterTrustChange({ projectId }: ProjectTrustChange): Promise<void> {
  const asked = new Map<string, Promise<boolean>>();
  const concerns = (directory: string): Promise<boolean> => {
    const known = asked.get(directory);
    if (known) return known;
    const answer = getFolderTrust(directory).then(
      (folder) => folder.projectId === projectId,
      () => true,
    );
    asked.set(directory, answer);
    return answer;
  };
  const anyConcerns = async (directories: readonly (string | null)[]) =>
    (await Promise.all(directories.filter((d) => d !== null).map(concerns))).includes(true);

  const { directory, compareLeft, compareRight, diff } = useChangesStore.getState();
  const changes = useChangesStore.getState;
  await Promise.all([
    anyConcerns([directory]).then((concerned) => {
      if (!concerned || changes().directory !== directory) return;
      void changes().loadChanges();
      if (changes().overviewStatus !== "idle") void changes().loadOverview();
    }),
    anyConcerns([compareLeft, compareRight]).then((concerned) => {
      if (concerned && changes().comparisonStatus !== "idle") void changes().compare();
    }),
    anyConcerns(diff ? diffDirectories(diff.source) : []).then((concerned) => {
      if (concerned && changes().diff?.source === diff?.source) void changes().reloadDiff();
    }),
    ...Object.values(usePushedChangesStore.getState().entries).map(async ({ branch }) => {
      if (await concerns(branch.directory)) void usePushedChangesStore.getState().load(branch);
    }),
    ...Object.keys(useFileStatusStore.getState().byDirectory).map(async (root) => {
      if (await concerns(root)) void useFileStatusStore.getState().load(root);
    }),
  ]);
}
