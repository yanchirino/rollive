/** Platforms listed as coming soon, in the order the lists show them. */
export const upcomingPlatforms = [
  'tiktok',
  'facebook',
  'instagram',
  'x',
  'linkedin',
  'vimeo',
  'rumble',
] as const;

export type UpcomingPlatform = (typeof upcomingPlatforms)[number];

export const upcomingNames: Record<UpcomingPlatform, string> = {
  tiktok: 'TikTok',
  facebook: 'Facebook',
  instagram: 'Instagram',
  x: 'X',
  linkedin: 'LinkedIn',
  vimeo: 'Vimeo',
  rumble: 'Rumble',
};
