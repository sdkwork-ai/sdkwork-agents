export interface ExpertDivisionRecord {
  /** The bare catalog division code (`academic`), matching an expert record's `divisionCode`. */
  code: string;
  /** Default-locale (Chinese) display name. */
  name: string;
  /** English display name. */
  nameEn: string;
  sortOrder: number;
  expertCount: number;
}
