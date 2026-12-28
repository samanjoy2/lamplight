import type { Account } from "./api";

type Props = { account: Account; onChange: (account: Account) => void };

export const LoginFields = ({ account, onChange }: Props) => (
  <>
    <label className="field">
      Tapo email
      <input
        type="email"
        value={account.email}
        onChange={(event) => onChange({ ...account, email: event.target.value })}
        autoComplete="off"
        required
      />
    </label>
    <label className="field">
      Tapo password
      <input
        type="password"
        value={account.password}
        onChange={(event) => onChange({ ...account, password: event.target.value })}
        autoComplete="off"
        required
      />
    </label>
  </>
);
