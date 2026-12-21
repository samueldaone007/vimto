// Avatar — circular monogram on surface-container-highest, or the profile
// image when avatar_url is set and loads. Decorative: adjacent visible text
// always names the user; a failed image falls back to the monogram.

import { useState } from 'react';

/** First letters of the first two words, or the first two characters of a single name. */
export function initialsFromName(name: string): string {
  const words = name.trim().split(/\s+/).filter(Boolean);
  if (words.length === 0) return '?';
  if (words.length === 1) {
    const chars = Array.from(words[0] ?? '');
    return (chars.length > 1 ? chars.slice(0, 2).join('') : (chars[0] ?? '?')).toUpperCase();
  }
  const first = Array.from(words[0] ?? '')[0] ?? '';
  const last = Array.from(words[words.length - 1] ?? '')[0] ?? '';
  const initials = `${first}${last}`.toUpperCase();
  return initials.length > 0 ? initials : '?';
}

export interface AvatarProps {
  name: string;
  url?: string | null;
  size?: 'sm' | 'md' | 'lg';
  className?: string;
}

export function Avatar({ name, url, size = 'md', className }: AvatarProps) {
  // Remember which URL failed instead of an effect: a new URL gets a fresh try.
  const [failedUrl, setFailedUrl] = useState<string | null>(null);
  const imageUrl = url?.trim() ?? '';
  const showImage = imageUrl.length > 0 && failedUrl !== imageUrl;
  const classes = ['avatar', `avatar--${size}`, className ?? ''].filter(Boolean).join(' ');

  return (
    <span className={classes} aria-hidden="true">
      {showImage ? (
        <img
          className="avatar__image"
          src={imageUrl}
          alt=""
          referrerPolicy="no-referrer"
          onError={() => setFailedUrl(imageUrl)}
        />
      ) : (
        <span className="avatar__initials">{initialsFromName(name)}</span>
      )}
    </span>
  );
}
