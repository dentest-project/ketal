Feature: Reset the password
  The code received by email allows choosing a new password, once.

  Background:
    Given these people are registered:
      | username | email             | password      |
      | Alice    | alice@example.com | correct horse |
    And Alice requested a password reset 5 minutes ago and received the code "magic code"

  Scenario: Resetting the password with the received code
    When I want to reset the password with:
      | code     | magic code     |
      | password | battery staple |
    Then the answer contains:
      | username | Alice             |
      | email    | alice@example.com |

  Scenario: The new password is the one to log in with
    When I want to reset the password with:
      | code     | magic code     |
      | password | battery staple |
    And I want to login with:
      | subject  | Alice          |
      | password | battery staple |
    Then it succeeds

  Scenario: The old password no longer works
    When I want to reset the password with:
      | code     | magic code     |
      | password | battery staple |
    And I want to login with:
      | subject  | Alice         |
      | password | correct horse |
    Then it fails because the credentials are invalid

  Scenario: A code can only be used once
    When I want to reset the password with:
      | code     | magic code     |
      | password | battery staple |
    And I want to reset the password with:
      | code     | magic code   |
      | password | another pass |
    Then it fails because the user does not exist

  Scenario: Nobody received this code
    When I want to reset the password with:
      | code     | unknown code   |
      | password | battery staple |
    Then it fails because the user does not exist

  Scenario: A password too long to log in with is refused
    When I want to reset the password with:
      | code     | magic code |
      | password | aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa |
    Then it fails because the params are invalid
