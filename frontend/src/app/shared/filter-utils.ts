export function filterItems<T>(items: T[], search: string, keys: (keyof T)[]): T[] {
  const term = search.trim().toLowerCase();
  if (!term) return items;
  return items.filter(item =>
    keys.some(key => {
      const val = item[key];
      if (val === null || val === undefined) return false;
      return String(val).toLowerCase().includes(term);
    })
  );
}
