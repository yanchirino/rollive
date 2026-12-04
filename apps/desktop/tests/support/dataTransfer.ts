/** Minimal DataTransfer for drag-and-drop events in jsdom. */
export function dataTransfer() {
  const data = new Map<string, string>();
  return {
    setData: (key: string, value: string) => data.set(key, value),
    getData: (key: string) => data.get(key) ?? '',
  };
}
