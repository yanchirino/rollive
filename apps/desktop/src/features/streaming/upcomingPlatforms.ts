/** Platforms listed as coming soon, in the order the lists show them. */
export const upcomingPlatforms = [
  'instagram',
  'tiktok',
  'facebook',
  'x',
  'linkedin',
  'vimeo',
  'rumble',
] as const;

export type UpcomingPlatform = (typeof upcomingPlatforms)[number];

export const upcomingNames: Record<UpcomingPlatform, string> = {
  instagram: 'Instagram',
  tiktok: 'TikTok',
  facebook: 'Facebook',
  x: 'X',
  linkedin: 'LinkedIn',
  vimeo: 'Vimeo',
  rumble: 'Rumble',
};
