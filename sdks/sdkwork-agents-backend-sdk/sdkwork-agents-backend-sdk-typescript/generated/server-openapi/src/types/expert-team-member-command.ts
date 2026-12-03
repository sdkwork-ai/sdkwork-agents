/** One ordered member of a team being created or replaced. The catalog slug selects the expert; the server resolves the managed-agent id from the tenant's own catalog and records the position from the array order. */
export interface ExpertTeamMemberCommand {
  expertSlug: string;
  /** The member's duty inside this team. */
  duty: string;
  /** What this member must read or do when the team runs. */
  instructions: string;
}
