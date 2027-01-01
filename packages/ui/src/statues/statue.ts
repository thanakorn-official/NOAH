/** A statue: one moai for each program, with the one thing that tells what it does. Made by art/make.py and
 *  art/icons.py in NOAH's repository, like everything else in this folder. */
export interface Statue {
  /** The program it stands for, which is where its colour comes from. */
  readonly of: string;
  /** 512 pixels on the longer side, and 128 for where it is small. */
  readonly large: string; readonly small: string;
  /** In the measure of the statues, where a head is 2 high. */
  readonly wide: number; readonly high: number;
  /** Where in the picture it is full, from the ground up, for one that fills. */
  readonly brim?: number;
}
