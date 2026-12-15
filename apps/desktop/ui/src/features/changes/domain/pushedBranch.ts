/** A pushed branch to compare with the one it would be merged into, both as `origin` has them. */
export interface PushedBranch {
  /** Any folder of the repository. */
  directory: string;
  branch: string;
  base: string;
  /** The last commit the host says it has; `null` when not known. */
  headCommit: string | null;
  /** Whether its files are wanted; else only how it stands against the local branch and the host. */
  withFiles: boolean;
}
