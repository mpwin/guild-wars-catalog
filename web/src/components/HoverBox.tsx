import type { ReactNode } from 'react';

import './HoverBox.css';

type HoverBoxProps = {
  content: ReactNode;
  children: ReactNode;
};

export function HoverBox({ content, children }: HoverBoxProps) {
  return (
    <div className="hover-box">
      {children}
      <div className="hover-box-popup">{content}</div>
    </div>
  );
}
