import { PlatformIcon } from "./PlatformIcon";
import { CloudCog, Eye, EyeOff, KeyRound } from "lucide-react";
import { useEffect, useState } from "react";
import type { AccountInput, Platform, PlatformId } from "../types";
import { Button, Field, IconButton } from "./Primitives";
import { Modal } from "./Modal";

const platformNotes: Record<PlatformId, string> = {
  unipus: "输入 U校园登录账号与密码，用于读取课程和学习资源。",
  welearn: "登录流程与学校 SSO 有关，请使用平时登录 WELearn 的账号。",
  chaoxing: "使用学习通手机号或学号登录，课程与作业会汇总到任务列表。",
  pigai: "登录后可同步提交中的作文，也可通过作文号直接查询。",
};

export function AccountForm({
  initialPlatform,
  platforms,
  onAdd,
  onCancel,
}: {
  initialPlatform: PlatformId;
  platforms: Platform[];
  onAdd: (input: AccountInput) => Promise<void>;
  onCancel: () => void;
}) {
  const [platform, setPlatform] = useState<PlatformId>(initialPlatform);
  const selectedPlatform = platforms.find((item) => item.id === platform);
  const [label, setLabel] = useState("");
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [showPassword, setShowPassword] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  useEffect(() => {
    if (!platforms.some((item) => item.id === platform) && platforms[0]) {
      setPlatform(platforms[0].id);
    }
  }, [platform, platforms]);

  const submit = async (event: React.FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    setError("");
    if (!username.trim() || !password) {
      setError("请填写登录账号和密码");
      return;
    }
    setBusy(true);
    try {
      await onAdd({
        platform,
        username: username.trim(),
        password,
        label: label.trim(),
      });
      setUsername("");
      setPassword("");
      setLabel("");
      onCancel();
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : "账号添加失败");
    } finally {
      setBusy(false);
    }
  };

  return (
    <Modal title="添加学习账号" description="登录凭据加密保存在本机。" onClose={onCancel}>
      <div className="modal-body">
        <div className="platform-picker" role="group" aria-label="选择学习平台">
          {platforms.map((item) => (
            <button
              type="button"
              key={item.id}
              className={`platform-choice ${platform === item.id ? "selected" : ""}`}
              onClick={() => setPlatform(item.id)}
              aria-pressed={platform === item.id}
            >
              <PlatformIcon id={item.id} label={item.label} />
              <strong>{item.label}</strong>
            </button>
          ))}
        </div>
        <div className="platform-note">
          <CloudCog size={18} />
          <div>
            <p>{platformNotes[platform]}</p>
            {selectedPlatform?.execution_mode === "python-compatibility" && (
              <small>此平台使用本机 Python 适配器同步。</small>
            )}
          </div>
        </div>
        <form className="account-form-grid" onSubmit={submit}>
          <Field label="账号备注" hint="可选，方便区分多个账号">
            <input
              value={label}
              onChange={(event) => setLabel(event.target.value)}
              placeholder="例如：主账号"
              autoComplete="off"
            />
          </Field>
          <Field label="登录账号">
            <input
              value={username}
              onChange={(event) => setUsername(event.target.value)}
              placeholder="手机号、学号或用户名"
              autoComplete="username"
              required
            />
          </Field>
          <Field label="登录密码">
            <div className="password-input">
              <input
                type={showPassword ? "text" : "password"}
                value={password}
                onChange={(event) => setPassword(event.target.value)}
                placeholder="请输入平台密码"
                autoComplete="current-password"
                required
              />
              <IconButton
                type="button"
                label={showPassword ? "隐藏密码" : "显示密码"}
                onClick={() => setShowPassword(!showPassword)}
              >
                {showPassword ? <EyeOff size={17} /> : <Eye size={17} />}
              </IconButton>
            </div>
          </Field>
          <div className="account-form-actions">
            <Button type="button" variant="secondary" onClick={onCancel} disabled={busy}>
              取消
            </Button>
            <Button
              type="submit"
              variant="primary"
              icon={<KeyRound size={16} />}
              disabled={busy}
            >
              {busy ? "正在连接并同步…" : "添加并同步"}
            </Button>
          </div>
          {error && <p role="alert" className="form-error">{error}</p>}
        </form>
      </div>
    </Modal>
  );
}
