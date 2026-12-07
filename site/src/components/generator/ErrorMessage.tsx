export function ErrorMessage({ message }: { message: string }) {
  return (
    <div className="error" id="error" role="alert" data-testid="error">
      {message}
    </div>
  );
}
