import { Environment, type FetchFunction, Network, RecordSource, Store } from 'relay-runtime';

// Define your fetch function
const fetchFn: FetchFunction = async (params, variables) => {
  const response = await fetch('/graphql', {
    method: 'POST',
    headers: {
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
