import { isServer } from '@solidjs/web';
import { Environment, type FetchFunction, Network, RecordSource, Store } from 'relay-runtime';

const GRAPHQL_ENDPOINT = isServer ? 'http://127.0.0.1:5000/graphql' : '/graphql';

// Define your fetch function
const fetchFn: FetchFunction = async (params, variables) => {
  const response = await fetch(GRAPHQL_ENDPOINT, {
    method: 'POST',
    headers: {
      Accept: 'application/graphql-response+json',
      'Content-Type': 'application/json',
    },
    body: JSON.stringify({
      query: params.text,
      variables,
    }),
  });

  return await response.json();
};

export function createRelayEnvironment() {
  // Create Relay environment
  return new Environment({
    network: Network.create(fetchFn),
    store: new Store(new RecordSource()),
  });
}
