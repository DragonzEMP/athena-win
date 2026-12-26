interface ArtworkWashProps {
  src: string | null;
  /** Screensaver: whisper-thin ambience over pure black */
  variant?: "default" | "ambient";
  className?: string;
}

export function ArtworkWash({
  src,
  variant = "default",
  className = "",
}: ArtworkWashProps) {
  if (!src) return null;
  const variantClass = variant === "ambient" ? "athena-artwork-wash--ambient" : "";
  return (
    <div className={`athena-artwork-wash ${variantClass} ${className}`} aria-hidden>
      <img src={src} alt="" className="athena-artwork-wash__img" />
      <div className="athena-artwork-wash__shade" />
      <div className="athena-artwork-wash__vignette" />
    </div>
  );
}