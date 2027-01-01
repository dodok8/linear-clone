import { createSignal, Errored, Loading, Show, type ParentProps } from 'solid-js';
import { graphql } from 'relay-runtime';
import { createLazyLoadQuery } from 'solid-relay';
import type { usersAuthEchoQuery } from '../__generated__/usersAuthEchoQuery.graphql';
import type { usersHelloQuery } from '../__generated__/usersHelloQuery.graphql';

const authEchoQuery = graphql`
  query usersAuthEchoQuery {
    authEcho
  }
`;

const helloQuery = graphql`
  query usersHelloQuery($name: String!) {
    hello(name: $name)
  }
`;

function HelloGreeting(props: { name: string }) {
  const data = createLazyLoadQuery<usersHelloQuery>(helloQuery, () => ({
    name: props.name,
  }));

  return (
    <p aria-live="polite" style={{ opacity: data.pending ? 0.6 : 1 }}>
      {data()?.hello}
    </p>
  );
}

function AuthEchoStatus() {
  const data = createLazyLoadQuery<usersAuthEchoQuery>(authEchoQuery, {});

  return <p data-testid="auth-echo">Auth: {data()?.authEcho}</p>;
}

// A layout route: pairing users.tsx with the users/ directory nests every
// page inside it under this component.
export default function UsersLayout(props: ParentProps) {
  const [inputName, setInputName] = createSignal('Sherry');
  const [submittedName, setSubmittedName] = createSignal<string | null>(null);

  const handleSubmit = (event: SubmitEvent) => {
    event.preventDefault();
    const nextName = inputName().trim();
    if (nextName) {
      setSubmittedName(nextName);
    }
  };

  return (
    <main>
      <h1>Users</h1>
      <Errored
        fallback={(error) => (
          <p>
            Auth check error:{' '}
            {error() instanceof Error ? (error() as Error).message : String(error())}
          </p>
        )}
      >
        <Loading fallback={<p>Checking auth…</p>}>
          <AuthEchoStatus />
        </Loading>
      </Errored>
      <section>
        <form onSubmit={handleSubmit}>
          <label>
            Name:{' '}
            <input
              type="text"
              value={inputName()}
              onInput={(event) => setInputName(event.currentTarget.value)}
              placeholder="Sherry"
            />
          </label>
          <button type="submit">Say Hello</button>
        </form>
        <Show when={submittedName()}>
          {(name) => (
            <Errored
              fallback={(error, reset) => (
                <div>
                  <p>
                    Error: {error() instanceof Error ? (error() as Error).message : String(error())}
                  </p>
                  <button type="button" onClick={reset}>
                    Retry
                  </button>
                </div>
              )}
            >
              <Loading fallback={<p>Loading greeting…</p>}>
                <HelloGreeting name={name()} />
              </Loading>
            </Errored>
          )}
        </Show>
      </section>
      {props.children}
    </main>
  );
}
