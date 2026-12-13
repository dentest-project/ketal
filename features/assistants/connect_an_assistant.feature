Feature: Connect an assistant
  An assistant connects to the Dentest MCP server with OAuth. The person approves the connection,
  then the assistant acts for them with the rights they gave it.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
    And Alice created the private project "Rocket"

  Scenario: An assistant learns how to connect
    Given I am not signed in
    When my assistant tries to list my projects
    Then my assistant is asked to authenticate
    And my assistant learns how to connect

  Scenario: The connected assistant acts for its person
    Given I am signed in as Alice
    When my assistant connects to read and write
    And my assistant wants to list my projects
    Then the answer lists:
      | title  |
      | Rocket |

  Scenario: An assistant allowed to read is offered what reads
    Given I am signed in as Alice
    When my assistant connects to read
    And my assistant looks at its tools
    Then the assistant is offered these tools:
      | ShowFeature    |
      | ListMyProjects |
    And the assistant is not offered these tools:
      | RenameProject |
      | CreateProject |

  Scenario: An assistant allowed to read cannot change things
    Given I am signed in as Alice
    When my assistant connects to read
    And my assistant tries to rename the project with:
      | project | Rocket |
      | title   | Apollo |
    Then my assistant is asked for the right to write

  Scenario: The assistant asks for a scope Dentest does not grant
    Given I am signed in as Alice
    When my assistant asks for the scope "admin"
    Then my assistant is told the scope is invalid

  Scenario: The assistant renews its tokens
    Given I am signed in as Alice
    When my assistant connects to read and write
    And my assistant renews its tokens
    And my assistant wants to list my projects
    Then the answer lists:
      | title  |
      | Rocket |

  Scenario: A refresh token cannot be used twice
    Given I am signed in as Alice
    When my assistant connects to read and write
    And my assistant renews its tokens
    And my assistant renews its tokens with the previous refresh token
    Then my assistant is told the grant is invalid

  Scenario: A disconnected assistant must connect again
    Given I am signed in as Alice
    When my assistant connects to read and write
    And I disconnect my assistant
    And my assistant tries to list my projects
    Then my assistant is told the token is invalid
    And my assistant is asked to authenticate
