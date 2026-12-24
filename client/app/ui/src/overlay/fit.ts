import { leastFit } from "./layout";

/** How many times a column can give something up: the levels of stage.css. */
const LEVELS = 4;

/** Takes parts of a column away until it fits in `room` (design px). `content`: whatever
 *  can change its height, so that it is measured again. */
export const fitted =
  (room: number, ...content: unknown[]) =>
  (column: HTMLElement) => {
    void content;
    const height = (level: number) => {
      column.dataset.fit = String(level);
      return column.offsetHeight;
    };
    column.dataset.fit = String(leastFit(LEVELS, height, room));
  };
