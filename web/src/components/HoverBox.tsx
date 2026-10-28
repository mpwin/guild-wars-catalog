import type { ReactNode } from 'react';

import './HoverBox.css';

type HoverBoxProps = {
  content: ReactNode;
  children: ReactNode;
};

export function HoverBox({ content, children }: HoverBoxProps) {
  return (
    <span className="hover-box">
      {children}
      <span className="hover-box-popup">{content}</span>
    </span>
  );
}
