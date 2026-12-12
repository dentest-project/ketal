Feature: Request a password reset
  Someone who forgot their password asks for a reset code, at most once every two hours.

  Background:
    Given these people are registered:
      | username | email             |
      | Alice    | alice@example.com |
      | Bob      | bob@example.com   |
    And Bob requested a password reset 30 minutes ago and received the code "first code"

  Scenario: Requesting a reset with the email
    When I want to request a password reset with:
      | subject | alice@example.com |
    Then it succeeds

  Scenario: Requesting a reset with the username
    When I want to request a password reset with:
      | subject | Alice |
    Then it succeeds

  Scenario: The received code allows resetting the password
    When I want to request a password reset with:
      | subject | Alice |
    And I want to reset the password with:
      | code     | reset code 1  |
      | password | correct horse |
    Then the answer contains:
      | username | Alice |

  Scenario: Nobody has this username or email
    When I want to request a password reset with:
      | subject | Charlie |
    Then it fails because the user does not exist

  Scenario: The previous request is too recent
    When I want to request a password reset with:
      | subject | Bob |
    Then it fails because the password reset request is too early
