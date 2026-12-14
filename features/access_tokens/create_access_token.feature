Feature: Create an access token
  A person creates an access token so that an agent can use Dentest for them.
  The token is shown once, when it is created.

  Background:
    Given Alice is registered
    And I am signed in as Alice

  Scenario: The new token is shown
    When I want to create an access token with:
      | name   | Continuous integration |
      | scopes | read and write         |
    Then the answer contains:
      | name         | Continuous integration |
      | scopes       | read, write            |
      | token        | dentest_pat_secret-1   |
      | last used at | nothing                |

  Scenario: The token is never shown again
    When I want to create an access token with:
      | name   | Continuous integration |
      | scopes | read                   |
    And I want to list my access tokens
    Then the answer lists:
      | name                   | scopes |
      | Continuous integration | read   |
    And the answer shows no token

  Scenario: Each token is different
    When I want to create an access token with:
      | name   | Continuous integration |
      | scopes | read                   |
    And I want to create an access token with:
      | name   | Continuous integration |
      | scopes | read                   |
    Then the answer contains:
      | token | dentest_pat_secret-2 |

  Scenario: A token lasts 90 days unless told otherwise
    When I want to create an access token with:
      | name   | Continuous integration |
      | scopes | read                   |
    Then the access token expires in 90 days

  Scenario Outline: Choosing how long the token lasts
    When I want to create an access token with:
      | name     | Continuous integration |
      | scopes   | read                   |
      | lifetime | <lifetime>             |
    Then the access token expires in <days> days

    Examples:
      | lifetime | days |
      | 30 days  | 30   |
      | 90 days  | 90   |
      | 1 year   | 365  |

  Scenario: A token that never expires
    When I want to create an access token with:
      | name     | Continuous integration |
      | scopes   | read                   |
      | lifetime | no expiry              |
    Then the answer contains:
      | expires at | nothing |

  Scenario: A token needs a name
    When I want to create an access token with:
      | name   | nothing |
      | scopes | read    |
    Then it fails because the params are invalid

  Scenario: The name of a token is at most 100 characters long
    When I want to create an access token with:
      | name   | A token whose name goes on and on, far beyond what anyone would read in a list of access tokens, until it is refused |
      | scopes | read                                                                                                                 |
    Then it fails because the params are invalid

  Scenario: A token needs at least one scope
    When I want to create an access token with:
      | name   | Continuous integration |
      | scopes | nothing                |
    Then it fails because the params are invalid

  Scenario: Only signed in people create access tokens
    Given I am not signed in
    When I want to create an access token with:
      | name   | Continuous integration |
      | scopes | read                   |
    Then I am denied access
