import type { RecordingInfo } from '$src/shared/bindings/RecordingInfo';
import type { DateRange } from './DateRange';
import { localDay } from './localDay';

export function visibleRecordings(
  list: readonly RecordingInfo[],
  { from, to }: DateRange,
): RecordingInfo[] {
  return list.filter((r) => {
    const day = localDay(new Date(r.modifiedMs));
    return (!from || day >= from) && (!to || day <= to);
  });
}
