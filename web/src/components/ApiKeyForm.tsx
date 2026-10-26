import './ApiKeyForm.css';

type ApiKeyFormProps = {
  onSubmit: (apiKey: string) => void;
};

export function ApiKeyForm({ onSubmit }: ApiKeyFormProps) {
  function submit(data: FormData) {
    const raw = data.get('apiKey');
    if (typeof raw !== 'string') return;

    const key = parseApiKey(raw);
    if (key) onSubmit(key);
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
