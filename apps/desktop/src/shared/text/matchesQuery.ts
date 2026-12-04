/** Whether `text` contains the trimmed `query`, ignoring case; an empty query matches all. */
export function matchesQuery(text: string, query: string): boolean {
  return text.toLowerCase().includes(query.trim().toLowerCase());
}
