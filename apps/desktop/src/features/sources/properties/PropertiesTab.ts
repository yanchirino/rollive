export const PropertiesTab = {
  Properties: 'properties',
  Filters: 'filters',
  Transform: 'transform',
} as const;

export type PropertiesTab = (typeof PropertiesTab)[keyof typeof PropertiesTab];
