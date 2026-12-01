/** Move the highlighted result up/down, wrapping around the ends. */
export function moveIndex(
  current: number,
  length: number,
  key: "ArrowUp" | "ArrowDown",
): number {
  if (length <= 0) return 0;
  const step = key === "ArrowDown" ? 1 : -1;
  return (((current + step) % length) + length) % length;
}
