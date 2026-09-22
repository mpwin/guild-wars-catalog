import { Link } from 'react-router';
import './Header.css';

export function Header() {
  return (
    <header className="header">
      <h1><Link to="/">Gron's Guild Wars Catalog</Link></h1>
    </header>
  );
}
