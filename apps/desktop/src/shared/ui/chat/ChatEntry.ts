/** A chat line as one side sees it; `author` is `null` for the studio, `at` is local time. */
export interface ChatEntry {
  author: string | null;
  text: string;
  mine: boolean;
  at: number;
}
