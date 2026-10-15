import { useParams } from 'react-router';

export function useRequiredParam(name: string): string {
  const param = useParams()[name];
  if (!param) throw new Error(`param :${name} is missing or empty`);
  return param;
}
