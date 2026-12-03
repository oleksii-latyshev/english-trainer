import { useEffect, useState } from 'react';

const ENTRANCE_MS = 1300;

export function useEntrance(): boolean {
  const [isEntering, setIsEntering] = useState(true);
  useEffect(() => {
    const timer = setTimeout(() => setIsEntering(false), ENTRANCE_MS);
    return () => clearTimeout(timer);
  }, []);
  return isEntering;
}
