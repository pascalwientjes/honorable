import * as OTPAuth from 'otpauth';
const subject = process.argv[2];
if (!subject || !/^[a-zA-Z0-9_-]+$/.test(subject)) {
  console.error('Usage: npm run admin:setup-2fa -- VERCEL_USER_ID');
  process.exit(1);
}
const secret = new OTPAuth.Secret({ size: 20 });
const totp = new OTPAuth.TOTP({ issuer: 'SWU Arnhem Admin', label: subject, secret, algorithm: 'SHA1', digits: 6, period: 30 });
console.log('PRIVATE: store this secret in your authenticator app and Vercel environment variables. Do not commit or share it.');
console.log('Authenticator manual setup key:', secret.base32);
console.log('Authenticator URI:', totp.toString());
console.log('Merge this entry into ADMIN_TOTP_SECRETS:', JSON.stringify({ [subject]: secret.base32 }));
