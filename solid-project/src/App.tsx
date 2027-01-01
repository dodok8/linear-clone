import { Title } from '@solidjs/meta';
import { Loading } from 'solid-js';
import { paths, Router } from './router';
import './App.css';
import { RelayEnvironmentProvider } from 'solid-relay';
import { createRelayEnvironment } from '../RelayEnvironment';

export default function App() {
  const environment = createRelayEnvironment();

  return (
    <RelayEnvironmentProvider environment={environment}>
      <Router>
        {(props) => (
          <>
            <Title>Solid App</Title>
            <nav>
              <a href={paths()}>Home</a>
              <a href={paths.users()}>Users</a>
            </nav>
            <Loading fallback={<main>Loading…</main>}>{props.children}</Loading>
          </>
        )}
      </Router>
    </RelayEnvironmentProvider>
  );
}
