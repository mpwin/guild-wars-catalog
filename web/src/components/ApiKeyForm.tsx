import './ApiKeyForm.css';

type ApiKeyFormProps = {
  setApiKey: (apiKey: string | null) => void;
};

export function ApiKeyForm({ setApiKey }: ApiKeyFormProps) {
  function submit(data: FormData) {
    const raw = data.get('apiKey');
    const key = typeof raw === 'string' ? parseApiKey(raw) : null;
    setApiKey(key);
  }

  return (
    <form className="api-key" action={submit}>
      <input name="apiKey" type="password" placeholder="API Key" />
      <button>Use Key</button>
    </form>
  );
}

function parseApiKey(input: string): string | null {
  const trimmed = input.trim();
  return trimmed ? trimmed : null;
}
