import type { FeaturedShelfItemRecord } from './featured-shelf-item-record';

/** The unified FeaturedShelfRecord plus the expert catalog's governance metadata. The presentation fields are identical to the shared contract; visibility, allowedRoleCodes and version round-trip the administration edit. */
export interface ExpertFeaturedShelfRecord {
  id: string;
  uuid: string;
  shelfCode: string;
  scope: 'expert';
  kind: 'item' | 'collection';
  title: string;
  description?: string | null;
  titleLocales?: Record<string, string>;
  descriptionLocales?: Record<string, string>;
  artworkUrl?: string | null;
  sortOrder: number;
  items: FeaturedShelfItemRecord[];
  visibility: 'private' | 'organization' | 'tenant' | 'public';
  allowedRoleCodes: string[];
  version: string;
}
