export class HCaptchaTimeoutException extends Error {
    constructor(message = 'HCaptcha timeout') {
        super(message);
        this.name = 'HCaptchaTimeoutException';
    }
}
