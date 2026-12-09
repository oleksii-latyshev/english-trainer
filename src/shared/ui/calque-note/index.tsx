type Props = {
  phrase: string;
  language: string;
  languageName: string;
};

export function CalqueNote({ phrase, language, languageName }: Props) {
  return (
    <p className="text-caption text-faint leading-copy m-0" data-calque-note>
      Copies {languageName}{' '}
      <span className="text-muted" lang={language}>
        “{phrase}”
      </span>
    </p>
  );
}
