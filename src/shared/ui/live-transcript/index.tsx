import { liveTranscript } from './styles';

type Props = {
  text: string;
  className?: string;
};

export function LiveTranscript({ text, className }: Props) {
  if (text === '') return null;
  const styles = liveTranscript();
  return (
    <article aria-label="Live transcript" className={styles.base({ className })}>
      <div className={styles.bubble()}>
        {text}
        <span aria-hidden="true" className={styles.caret()} />
      </div>
      <div className={styles.caption()}>Live transcript</div>
    </article>
  );
}
