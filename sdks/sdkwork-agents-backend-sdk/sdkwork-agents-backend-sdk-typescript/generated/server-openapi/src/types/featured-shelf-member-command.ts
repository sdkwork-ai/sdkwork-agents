export interface FeaturedShelfMemberCommand {
  /** The owning catalog's key; an expert agent id here. */
  itemKey: string;
  sortOrder?: number;
  installWithCollection?: boolean;
  displayName?: string | null;
  displayDescription?: string | null;
}
