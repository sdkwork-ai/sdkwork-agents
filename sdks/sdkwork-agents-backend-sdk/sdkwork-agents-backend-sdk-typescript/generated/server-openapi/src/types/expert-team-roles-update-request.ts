/** Replace the role codes allowed to see one expert team. An empty list means every role. */
export interface ExpertTeamRolesUpdateRequest {
  /** IAM role codes allowed to see the team. */
  allowedRoleCodes: string[];
}
