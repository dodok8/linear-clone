import { getRequestEvent, isServer } from '@solidjs/web';
import { Environment, type FetchFunction, Network, RecordSource, Store } from 'relay-runtime';

const GRAPHQL_ENDPOINT = isServer ? 'http://127.0.0.1:5100/graphql' : '/graphql';

export function createRelayEnvironment() {
  const requestEvent = isServer ? getRequestEvent() : undefined;
  const ssrCookie = requestEvent?.request.headers.get('cookie') ?? undefined;
  const ssrAuthorization = requestEvent?.request.headers.get('authorization') ?? undefined;

  const fetchFn: FetchFunction = async (params, variables) => {
    const headers: Record<string, string> = {
      Accept: 'application/graphql-response+json',
      'Content-Type': 'application/json',
    };
    if (ssrCookie) {
      headers.Cookie = ssrCookie;
    }
    if (ssrAuthorization) {
      headers.Authorization = ssrAuthorization;
    }

    const response = await fetch(GRAPHQL_ENDPOINT, {
      method: 'POST',
      credentials: 'include',
      headers,
      body: JSON.stringify({
        query: params.text,
        variables,
      }),
    });

    return await response.json();
  };

  // Create Relay environment
  return new Environment({
    network: Network.create(fetchFn),
    store: new Store(new RecordSource()),
  });
}
